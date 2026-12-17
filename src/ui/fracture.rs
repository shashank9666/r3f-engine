use super::*;
use crate::{mesh_ops::Pattern, ui::modes::Mode};
use glam::Vec3;
use std::cell::RefCell;

#[derive(Default)]
pub(crate) struct Workspace {
    draft: Option<Draft>,
    explode: f32,
    hide: bool,
    highlight: bool,
    picked: HashSet<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cutter {
    Voronoi,
    Grid,
    Planar,
    Slice,
    Brick,
    Octants,
}

impl Cutter {
    fn label(self) -> &'static str {
        match self {
            Self::Voronoi => "Voronoi",
            Self::Grid => "Uniform Grid",
            Self::Planar => "Planar",
            Self::Slice => "Slice",
            Self::Brick => "Brick",
            Self::Octants => "Curved Octants",
        }
    }
    fn for_object(object: &Object) -> &'static [Self] {
        if object.fracture_mesh.is_some() || object.volume.is_some() { return &[]; }
        match object.shape {
            Primitive::Box => &[Self::Voronoi, Self::Grid, Self::Planar, Self::Slice, Self::Brick],
            Primitive::Sphere => &[Self::Octants],
            _ => &[],
        }
    }
}

struct Draft {
    index: usize,
    source: Object,
    cutter: Cutter,
    cells: [u8; 3],
    axis: usize,
    fraction: f32,
    slices: u8,
    sites: u8,
    seed: u32,
    bonded: bool,
    break_impulse: f32,
    pieces: RefCell<Option<(Pattern, Result<Vec<Object>, &'static str>)>>,
}

impl Draft {
    fn pattern(&self) -> Pattern {
        match self.cutter {
            Cutter::Voronoi => Pattern::Voronoi { sites: self.sites, seed: self.seed },
            Cutter::Grid => Pattern::Grid(self.cells),
            Cutter::Planar => Pattern::Plane {
                axis: self.axis,
                fraction: self.fraction,
            },
            Cutter::Slice => {
                let mut cells = [1; 3];
                cells[self.axis] = self.slices;
                Pattern::Grid(cells)
            }
            Cutter::Brick => {
                Pattern::Brick([self.cells[0].max(2), self.cells[1].max(2), self.cells[2]])
            }
            Cutter::Octants => Pattern::Octants,
        }
    }

    fn generated(&self) -> Result<Vec<Object>, &'static str> {
        let mut pieces = self.pieces.borrow_mut();
        let pattern = self.pattern();
        if pieces.as_ref().is_none_or(|(previous, _)| *previous != pattern) {
            *pieces = Some((pattern, pattern.generate(&self.source)));
        }
        pieces.as_ref().unwrap().1.clone()
    }
}

impl Workspace {
    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }

    fn open(&mut self, index: usize, source: Object, cutter: Cutter) {
        self.close();
        self.explode = 0.35;
        self.highlight = true;
        let break_impulse = (Vec3::from(source.size).element_product() * 1.35)
            .clamp(crate::fracture_mesh::MIN_BREAK_IMPULSE, crate::fracture_mesh::MAX_BREAK_IMPULSE);
        self.draft = Some(Draft {
            index,
            source,
            cutter,
            cells: [2, 2, 2],
            axis: 0,
            fraction: 0.5,
            slices: 3,
            sites: 12,
            seed: 19,
            bonded: cutter != Cutter::Octants,
            break_impulse,
            pieces: RefCell::default(),
        });
    }

    pub(crate) fn pick(&mut self, index: Option<usize>, additive: bool) {
        if !additive {
            self.picked.clear();
        }
        if let Some(i) = index {
            if !self.picked.remove(&i) {
                self.picked.insert(i);
            }
        }
    }

    fn preview(&self, pieces: Vec<Object>, source: &Object) -> Vec<(usize, Object, bool)> {
        let center = Vec3::from(source.position);
        pieces
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !self.hide || self.picked.is_empty() || self.picked.contains(i))
            .map(|(i, mut piece)| {
                let offset = Vec3::from(piece.position) - center;
                piece.position = (center + offset * (1. + self.explode)).to_array();
                (i, piece, self.highlight && self.picked.contains(&i))
            })
            .collect()
    }
}

impl Editor {
    pub(crate) fn choose_fracture_source(&mut self, index: usize) -> bool {
        self.choose_fracture_source_with(index, None)
    }

    fn choose_fracture_source_with(&mut self, index: usize, requested: Option<Cutter>) -> bool {
        if self.editor_mode() != Mode::Fracture || self.sim.is_some()
            || self.animation_preview || self.free_camera.is_some()
            || self.workspace.hidden.contains(&index)
        {
            return false;
        }
        let Some(source) = self.doc.scene.objects.get(index).cloned() else { return false; };
        let compatible = Cutter::for_object(&source);
        let Some(cutter) = requested.or_else(|| compatible.first().copied())
            .filter(|cutter| compatible.contains(cutter)) else { return false; };
        self.doc.selected = Some(index);
        self.workspace.fracture.open(index, source, cutter);
        true
    }

    pub(crate) fn fracture_draft_active(&self) -> bool {
        self.editor_mode() == Mode::Fracture
            && self.sim.is_none()
            && !self.animation_preview
            && self.free_camera.is_none()
            && self.workspace.fracture.draft.as_ref().is_some_and(|d| {
                self.doc.selected == Some(d.index)
                    && !self.workspace.hidden.contains(&d.index)
                    && self.doc.scene.objects.get(d.index) == Some(&d.source)
            })
    }

    pub(crate) fn fracture_preview(&self) -> Option<Vec<(usize, Object, bool)>> {
        let state = &self.workspace.fracture;
        let d = state
            .draft
            .as_ref()
            .filter(|_| self.fracture_draft_active())?;
        Some(state.preview(d.generated().ok()?, &d.source))
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_fracture_workspace(&mut self) -> Pattern {
        self.select_workspace(6);
        let source = Object::new(Primitive::Box, 1, Vec3::new(0., 3., 0.));
        self.doc.scene.objects = vec![source.clone()];
        self.doc.selected = Some(0);
        self.camera.focus = Vec3::from(source.position);
        self.camera.radius = 4.5;
        self.workspace
            .fracture
            .open(0, source.clone(), Cutter::Brick);
        let pattern = self.workspace.fracture.draft.as_ref().unwrap().pattern();
        self.workspace.fracture.explode = 0.9;
        self.workspace.fracture.pick(Some(3), false);
        assert_eq!(self.fracture_preview().unwrap().len(), 10);
        pattern
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_solid_fracture(&mut self, shot: &str) {
        self.select_workspace(6);
        self.doc.scene = crate::scene::Scene::example();
        self.doc.scene.name = "Solid Fracture Lab".into();
        let mut source = Object::new(Primitive::Box, 1, Vec3::new(0., 4., 0.));
        source.name = "Painted Stone".into();
        source.size = [3.4, 2.8, 3.2];
        source.rotation = [18., 34., -21.];
        source.color = [118, 214, 248];
        source.restitution = 0.15;
        let mut floor = Object::new(Primitive::Box, 0, Vec3::new(0., -0.5, 0.));
        floor.name = "Concrete Floor".into();
        floor.size = [38., 1., 38.];
        floor.dynamic = false;
        floor.color = [158, 168, 181];
        let lab = shot == "bonded-lab";
        let originals = if lab {
            crate::scene::Scene::parse(include_str!("../../scenes/fracture-lab.json"))
                .expect("bundled fracture lab").objects
        } else {
            vec![source, floor]
        };
        let source = originals[0].clone();
        let first_piece = originals.len() - 1;
        let indices = first_piece..first_piece + 12;
        self.doc.scene.objects = originals.clone();
        self.doc.selected = Some(0);
        self.camera.focus = Vec3::new(0., 3.5, 0.);
        self.camera.radius = 11.5;
        self.camera.yaw = 0.72;
        self.camera.pitch = 0.38;
        self.workspace.fracture.open(0, source.clone(), Cutter::Voronoi);
        self.workspace.fracture.explode = 0.65;
        let draft = self.workspace.fracture.draft.as_ref().unwrap();
        let pattern = draft.pattern();
        let mut expected = draft.generated().expect("valid closed cells");
        let bonded = shot.starts_with("bonded");
        let threshold = bonded.then_some(draft.break_impulse);
        if let Some(break_impulse) = threshold {
            let bond = crate::fracture_mesh::Bond { group: self.doc.scene.next_fracture_group(), break_impulse };
            for chunk in &mut expected { chunk.fracture_bond = Some(bond); }
        }
        assert_eq!(expected.len(), 12);
        self.action(Action::ApplyFracture(pattern, threshold));
        assert_eq!(&self.doc.scene.objects[first_piece..], &expected);
        assert_eq!(&self.doc.scene.objects[..first_piece], &originals[1..]);
        if let Some(path) = std::env::var_os("R3F_FRACTURE_FIXTURE") {
            self.doc.scene.save(std::path::Path::new(&path)).expect("save actual editor fracture result");
        }
        let before = self.doc.scene.clone();
        self.action(Action::Play);
        let first;
        {
            let sim = self.sim.as_mut().expect("real editor Play action starts simulation");
            for _ in 0..12 { sim.tick(); }
            assert_eq!(sim.bonded_group_count(), usize::from(bonded));
            let separation = sim.model(first_piece).w_axis.distance(sim.model(first_piece+1).w_axis);
            if bonded {
                assert!((separation - Vec3::from(expected[0].position).distance(expected[1].position.into())).abs() < 1e-4);
            }
            for _ in 12..180 { sim.tick(); }
            assert_eq!(sim.bonded_group_count(), 0);
            assert!(sim.contact_starts >= 12);
            first = indices.clone().map(|i| sim.model(i)).collect::<Vec<_>>();
            for (m, chunk) in first.iter().zip(&expected) {
                let low = chunk.fracture_mesh.as_ref().unwrap().vertices()
                    .map(|vertex| m.transform_point3(vertex).y).fold(f32::INFINITY, f32::min);
                assert!(low > -0.09 && m.w_axis.y < chunk.position[1] - 0.5,
                    "chunk {} did not land cleanly (origin {:?}, lowest vertex {low})",
                    chunk.name, m.w_axis);
            }
        }
        self.action(Action::Stop);
        assert_eq!(self.doc.scene, before);
        self.action(Action::Play);
        {
            let sim = self.sim.as_mut().expect("second Play action starts clean simulation");
            let ticks = if shot == "bonded-air" { 12 } else { 180 };
            for _ in 0..ticks { sim.tick(); }
            if ticks == 180 {
                assert!(indices.clone().zip(first).all(|(i, pose)| sim.model(i) == pose));
            } else {
                assert_eq!(sim.bonded_group_count(), 1);
            }
            sim.paused = true;
        }
        if shot == "preview" {
            self.action(Action::Stop);
            self.action(Action::Undo);
            assert_eq!(self.doc.scene.objects, originals);
            self.workspace.fracture.open(0, source, Cutter::Voronoi);
            self.workspace.fracture.explode = 0.65;
        } else if shot != "bonded-air" {
            self.camera.focus.y = 1.1;
            self.camera.radius = 13.0;
        }
    }

    pub(super) fn fracture_panel(&mut self, ctx: &Context, action: &mut Option<Action>) {
        if !self.fracture_draft_active() || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.workspace.fracture.close();
        }
        let can_edit = self.sim.is_none() && !self.animation_preview && self.free_camera.is_none();
        let source = self
            .doc
            .selected
            .filter(|i| !self.workspace.hidden.contains(i))
            .and_then(|i| self.doc.scene.objects.get(i).cloned().map(|obj| (i, obj)));
        let total = self.doc.scene.objects.len();
        let candidates = self.doc.scene.objects.iter().enumerate()
            .filter(|(i, actor)| !self.workspace.hidden.contains(i) && !Cutter::for_object(actor).is_empty())
            .map(|(i, actor)| (i, actor.name.clone(), Cutter::for_object(actor))).collect::<Vec<_>>();
        let mut chosen = None;
        let locked = if self.sim.is_some() { "Stop physics playback to edit fracture." }
            else { "Return to free Perspective view to edit fracture." };
        let runtime_bonds = self.sim.as_ref().map(|sim| sim.bonded_group_count());
        let applied_count = self.doc.scene.objects.iter().enumerate().filter(|(i, o)| {
            (o.fracture_mesh.is_some() || o.shape.sphere_octant_sign().is_some())
                && !self.sim.as_ref().is_some_and(|sim| sim.is_destroyed(*i))
        }).count();
        let open = |state: &mut Workspace, cutter| {
            if let Some((i, obj)) = source.as_ref() {
                state.open(*i, obj.clone(), cutter);
            }
        };
        SidePanel::left("fracture-dock")
            .frame(Frame::NONE.fill(STRIP).inner_margin(6))
            .resizable(true).default_width(398.).width_range(345. ..=520.)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Fracture Mode");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, Icon::Close, "Return to Selection Mode", MUTED) {
                            self.set_editor_mode(Mode::Selection);
                        }
                    });
                });
                ui.separator();
                ui.horizontal_top(|ui| {
                    let state = &mut self.workspace.fracture;
                    let cutters = source.as_ref().map_or(&[][..], |(_, o)| Cutter::for_object(o));
                    let stats = state.draft.as_ref().and_then(|d| d.generated().ok()).map_or(0, |p| p.len());
                    ui.allocate_ui_with_layout(vec2(105., ui.available_height()), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(105.);
                        ScrollArea::vertical().id_salt("fracture-tools").show(ui, |ui| {
                            ui.set_width(99.);
                            ui.spacing_mut().item_spacing.y = 5.;
                            section(ui, "Generate", |ui| {
                                if tile(ui, Icon::Add, "New", can_edit && !cutters.is_empty(), false)
                                    .on_hover_text("Start a non-destructive fracture preview for the selected actor.")
                                    .on_disabled_hover_text(if can_edit { "Choose an intact box or sphere first." } else { locked }).clicked() {
                                    open(state, cutters[0]);
                                }
                                if tile(ui, Icon::Reset, "Reset", state.draft.is_some(), false)
                                    .on_hover_text("Discard the draft. Use Undo to reverse an applied cut.")
                                    .on_disabled_hover_text("There is no preview to discard.").clicked() {
                                    state.close();
                                }
                            });
                            section(ui, "Select", |ui| {
                                if tile(ui, Icon::Layers, "All", stats > 0, false)
                                    .on_disabled_hover_text("Start a fracture preview to select chunks.").clicked() {
                                    state.picked = (0..stats).collect();
                                }
                                if tile(ui, Icon::Select, "Invert", stats > 0, false)
                                    .on_disabled_hover_text("Start a fracture preview to select chunks.").clicked() {
                                    state.picked = (0..stats).filter(|i| !state.picked.contains(i)).collect();
                                }
                                if tile(ui, Icon::Close, "None", stats > 0, false)
                                    .on_disabled_hover_text("Start a fracture preview to select chunks.").clicked() {
                                    state.picked.clear();
                                }
                            });
                            section(ui, "Fracture", |ui| {
                                for (cutter, icon) in [
                                    (Cutter::Voronoi,Icon::Select), (Cutter::Grid,Icon::Grid), (Cutter::Planar,Icon::Details),
                                    (Cutter::Slice,Icon::Layers), (Cutter::Brick,Icon::Box),
                                    (Cutter::Octants,Icon::Sphere),
                                ] {
                                    let ready = cutters.contains(&cutter);
                                    let options = candidates.iter().filter(|(_, _, kinds)| kinds.contains(&cutter));
                                    let available = options.clone().next().is_some();
                                    let response = tile(ui, icon, cutter.label(), can_edit && (ready || available),
                                        state.draft.as_ref().is_some_and(|d| d.cutter == cutter))
                                        .on_disabled_hover_text(if !can_edit { locked } else if cutter == Cutter::Octants {
                                            "Add or show an intact sphere for Curved Octants."
                                        } else {
                                            "Add or show an intact box for this cutter."
                                        });
                                    if ready {
                                        if response.clicked() { open(state, cutter); }
                                    } else if can_edit && available {
                                        let response = response.on_hover_text("Choose a compatible actor, then start this cutter.");
                                        popup(ui, response, |ui| {
                                            ui.strong(format!("{}: choose an actor", cutter.label()));
                                            ScrollArea::vertical().max_height(220.).show(ui, |ui| {
                                                for (index, name, _) in options {
                                                    if ui.button(name).clicked() {
                                                        chosen = Some((*index, cutter));
                                                        ui.memory_mut(|m| m.close_popup());
                                                    }
                                                }
                                            });
                                        });
                                    }
                                }
                            });
                        });
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ScrollArea::vertical().id_salt("fracture-settings").show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            section(ui, "View Settings", |ui| {
                                ui.add_enabled_ui(state.draft.is_some(), |ui| {
                                    ui.label("Explode Amount");
                                    ui.add(Slider::new(&mut state.explode, 0. ..=2.).fixed_decimals(2));
                                    ui.add_enabled(state.hide || !state.picked.is_empty(),
                                        Checkbox::new(&mut state.hide, "Hide Unselected"))
                                        .on_disabled_hover_text("Select one or more chunks to isolate.");
                                    ui.checkbox(&mut state.highlight, "Highlight Selected");
                                });
                            });
                            section(ui, "Fracture Settings", |ui| {
                                let Some(draft) = &mut state.draft else {
                                    if !can_edit {
                                        ui.weak(locked);
                                        if self.sim.is_some() {
                                            if ui.button("Stop Physics").clicked() { *action = Some(Action::Stop); }
                                        } else if ui.button("Return to Free Perspective").clicked() {
                                            *action = Some(Action::Projection(crate::camera::Projection::Perspective));
                                        }
                                    } else if cutters.is_empty() {
                                        ui.weak("Choose an intact actor to start a fracture preview.");
                                        if !candidates.is_empty() {
                                            ComboBox::from_id_salt("native-fracture-source")
                                                .selected_text("Choose an actor...")
                                                .show_ui(ui, |ui| {
                                                    for (index, name, _) in &candidates {
                                                        if ui.button(name).clicked() {
                                                            *action = Some(Action::ChooseFractureSource(*index));
                                                            ui.close_menu();
                                                        }
                                                    }
                                                });
                                        }
                                        ui.horizontal_wrapped(|ui| {
                                            for (label, shape) in [("Add Box", Primitive::Box), ("Add Sphere", Primitive::Sphere)] {
                                                if ui.add_enabled(total < LIMIT, Button::new(label))
                                                    .on_disabled_hover_text("This level is at its actor limit.").clicked()
                                                {
                                                    *action = Some(Action::AddFractureSource(shape));
                                                }
                                            }
                                        });
                                    } else {
                                        ui.weak("Choose a cutter to preview its pieces.");
                                        if ui.button("Start Preview").clicked() {
                                            open(state, cutters[0]);
                                        }
                                    }
                                    return;
                                };
                                ui.label(RichText::new(&draft.source.name).strong().color(TEXT));
                                ui.label(draft.cutter.label());
                                let before = draft.pattern();
                                match draft.cutter {
                                    Cutter::Voronoi => {
                                        ui.add(Slider::new(&mut draft.sites, 2..=24).text("Solid pieces"));
                                        ui.horizontal(|ui| {
                                            ui.label("Seed");
                                            ui.add(DragValue::new(&mut draft.seed).range(0..=999_999));
                                        });
                                        ui.weak("Closed chunks with new interior faces.");
                                    }
                                    Cutter::Grid | Cutter::Brick => {
                                        let min = if draft.cutter == Cutter::Brick { [2,2,1] } else { [1;3] };
                                        Grid::new("fracture-cells").show(ui, |ui| {
                                            for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                                                ui.label(format!("{axis} divisions"));
                                                ui.add(DragValue::new(&mut draft.cells[i]).range(min[i]..=4));
                                                ui.end_row();
                                            }
                                        });
                                    }
                                    Cutter::Planar | Cutter::Slice => {
                                        ui.horizontal(|ui| {
                                            ui.label("Local axis");
                                            for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                                                ui.selectable_value(&mut draft.axis, i, axis);
                                            }
                                        });
                                        if draft.cutter == Cutter::Planar {
                                            ui.add(Slider::new(&mut draft.fraction, 0.05..=0.95).text("Cut offset"));
                                        } else {
                                            ui.add(Slider::new(&mut draft.slices, 2..=4).text("Pieces"));
                                        }
                                    }
                                    Cutter::Octants => { ui.weak("Eight capped pieces with curved outer surfaces."); }
                                }
                                let pattern = draft.pattern();
                                if before != pattern { state.picked.clear(); state.hide = false; }
                                let result = draft.generated();
                                let fits = result.as_ref().is_ok_and(|p| total - 1 + p.len() <= LIMIT);
                                if let Err(err) = &result { ui.weak(*err); }
                                if draft.cutter != Cutter::Octants {
                                    ui.checkbox(&mut draft.bonded, "Keep bonded until impact");
                                    if draft.bonded {
                                        ui.horizontal(|ui| {
                                            ui.label("Break impulse");
                                            ui.add(DragValue::new(&mut draft.break_impulse)
                                                .range(crate::fracture_mesh::MIN_BREAK_IMPULSE..=crate::fracture_mesh::MAX_BREAK_IMPULSE)
                                                .speed(0.25).suffix(" N·s"));
                                        });
                                    }
                                }
                                if result.is_ok() && !fits {
                                    ui.weak(format!("This cut exceeds the {LIMIT}-actor scene limit."));
                                }
                                if !draft.source.keys.is_empty() {
                                    ui.weak("The source's animation track will not be copied to the pieces.");
                                }
                                if ui.add_enabled(fits, Button::new("Apply Fracture").fill(ACTIVE)).clicked() {
                                    let strength = (draft.cutter != Cutter::Octants && draft.bonded)
                                        .then_some(draft.break_impulse);
                                    *action = Some(Action::ApplyFracture(pattern, strength));
                                }
                                ui.weak("Press Play to simulate; Stop restores the original arrangement.");
                            });
                            section(ui, "Level Statistics", |ui| {
                                let pieces = state.draft.as_ref().and_then(|d| d.generated().ok()).unwrap_or_default();
                                Grid::new("fracture-stats").striped(true).show(ui, |ui| {
                                    for field in ["Level", "Pieces", "Colliders"] { ui.strong(field); }
                                    ui.end_row();
                                    let (label, count) = if state.draft.is_some() {
                                        ("Preview", pieces.len())
                                    } else {
                                        ("Applied", applied_count)
                                    };
                                    ui.label(label);
                                    ui.label(count.to_string());
                                    ui.label(count.to_string());
                                    ui.end_row();
                                });
                                if let Some(count) = runtime_bonds {
                                    ui.weak(format!("Bonded groups in Play: {count}"));
                                }
                                if !pieces.is_empty() {
                                    ui.weak(format!("{} selected · Ctrl+click to toggle", state.picked.len()));
                                    for (i, piece) in pieces.iter().enumerate() {
                                        if ui.selectable_label(state.picked.contains(&i), piece.name.as_str()).clicked() {
                                            state.pick(Some(i), ui.input(|input| input.modifiers.command));
                                        }
                                    }
                                }
                            });
                        });
                    });
                });
            });
        if let Some((index, cutter)) = chosen {
            self.choose_fracture_source_with(index, Some(cutter));
        }
    }
}

fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    Frame::NONE.fill(PANEL).inner_margin(5).show(ui, |ui| {
        ui.set_width(ui.available_width());
        CollapsingHeader::new(RichText::new(title).strong())
            .default_open(true)
            .show(ui, add);
    });
    ui.add_space(3.);
}

fn tile(ui: &mut Ui, icon: Icon, label: &str, enabled: bool, selected: bool) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::click());
        let ink = if enabled {
            TEXT
        } else {
            Color32::from_gray(101)
        };
        let bg = if selected {
            ACTIVE
        } else if response.hovered() {
            HOVER
        } else {
            FIELD
        };
        ui.painter().rect_filled(rect, 3, bg);
        glyph(ui.painter(), rect.center_top() + vec2(0., 12.), icon, ink);
        ui.painter().text(
            rect.center_bottom() - vec2(0., 9.),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(11.),
            ink,
        );
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
        response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explode_and_isolate_only_change_preview() {
        let source = Object::new(Primitive::Box, 1, Vec3::new(0., 3., 0.));
        let mut workspace = Workspace::default();
        workspace.open(0, source.clone(), Cutter::Brick);
        let pattern = workspace.draft.as_ref().unwrap().pattern();
        let baseline = pattern.generate(&source).unwrap();
        assert_eq!(baseline.len(), 10);
        workspace.pick(Some(3), false);
        workspace.hide = true;
        let preview = workspace.preview(baseline.clone(), &source);
        assert_eq!(preview.len(), 1);
        assert_eq!(preview[0].0, 3);
        assert!(preview[0].2);
        assert_ne!(preview[0].1.position, baseline[3].position);
        assert_eq!(baseline, pattern.generate(&source).unwrap());
        workspace.picked.clear();
        assert_eq!(workspace.preview(baseline, &source).len(), 10);
    }
}

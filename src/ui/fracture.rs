use super::*;
use crate::{mesh_ops::Pattern, ui::modes::Mode};
use glam::Vec3;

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
    Grid,
    Planar,
    Slice,
    Brick,
    Octants,
}

impl Cutter {
    fn label(self) -> &'static str {
        match self {
            Self::Grid => "Uniform Grid",
            Self::Planar => "Planar",
            Self::Slice => "Slice",
            Self::Brick => "Brick",
            Self::Octants => "Curved Octants",
        }
    }
    fn for_shape(shape: Primitive) -> &'static [Self] {
        match shape {
            Primitive::Box => &[Self::Grid, Self::Planar, Self::Slice, Self::Brick],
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
}

impl Draft {
    fn pattern(&self) -> Pattern {
        match self.cutter {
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
}

impl Workspace {
    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }

    fn open(&mut self, index: usize, source: Object, cutter: Cutter) {
        self.close();
        self.explode = 0.35;
        self.highlight = true;
        self.draft = Some(Draft {
            index,
            source,
            cutter,
            cells: [2, 2, 2],
            axis: 0,
            fraction: 0.5,
            slices: 3,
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
            .filter(|(i, _)| !self.hide || self.picked.contains(i))
            .map(|(i, mut piece)| {
                let offset = Vec3::from(piece.position) - center;
                piece.position = (center + offset * (1. + self.explode)).to_array();
                (i, piece, self.highlight && self.picked.contains(&i))
            })
            .collect()
    }
}

impl Editor {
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
        Some(state.preview(d.pattern().generate(&d.source).ok()?, &d.source))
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
                    let cutters = source.as_ref().map_or(&[][..], |(_, o)| Cutter::for_shape(o.shape));
                    let stats = state.draft.as_ref().and_then(|d| d.pattern().generate(&d.source).ok()).map_or(0, |p| p.len());
                    ui.allocate_ui_with_layout(vec2(105., ui.available_height()), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(105.);
                        ScrollArea::vertical().id_salt("fracture-tools").show(ui, |ui| {
                            ui.set_width(99.);
                            ui.spacing_mut().item_spacing.y = 5.;
                            section(ui, "Generate", |ui| {
                                if tile(ui, Icon::Add, "New", can_edit && !cutters.is_empty(), false)
                                    .on_hover_text("Start a non-destructive fracture preview for the selected actor.").clicked() {
                                    open(state, cutters[0]);
                                }
                                if tile(ui, Icon::Reset, "Reset", state.draft.is_some(), false)
                                    .on_hover_text("Discard the draft. Use Undo to reverse an applied cut.").clicked() {
                                    state.close();
                                }
                            });
                            section(ui, "Select", |ui| {
                                if tile(ui, Icon::Layers, "All", stats > 0, false).clicked() {
                                    state.picked = (0..stats).collect();
                                }
                                if tile(ui, Icon::Select, "Invert", stats > 0, false).clicked() {
                                    state.picked = (0..stats).filter(|i| !state.picked.contains(i)).collect();
                                }
                                if tile(ui, Icon::Close, "None", stats > 0, false).clicked() {
                                    state.picked.clear();
                                }
                            });
                            section(ui, "Fracture", |ui| {
                                ui.add_enabled_ui(can_edit, |ui| {
                                    for (cutter, icon) in [
                                        (Cutter::Grid,Icon::Grid), (Cutter::Planar,Icon::Details),
                                        (Cutter::Slice,Icon::Layers), (Cutter::Brick,Icon::Box),
                                        (Cutter::Octants,Icon::Sphere),
                                    ] {
                                        if tile(ui, icon, cutter.label(), cutters.contains(&cutter),
                                            state.draft.as_ref().is_some_and(|d| d.cutter == cutter)).clicked() {
                                            open(state, cutter);
                                        }
                                    }
                                });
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
                                    ui.checkbox(&mut state.hide, "Hide Unselected");
                                    ui.checkbox(&mut state.highlight, "Highlight Selected");
                                });
                            });
                            section(ui, "Fracture Settings", |ui| {
                                let Some(draft) = &mut state.draft else {
                                    ui.weak(if !can_edit { "Stop playback or return to the free viewport." }
                                        else if cutters.is_empty() { "Select an intact box or sphere." }
                                        else { "Choose a cutter to preview its pieces." });
                                    return;
                                };
                                ui.label(RichText::new(&draft.source.name).strong().color(TEXT));
                                ui.label(draft.cutter.label());
                                let before = draft.pattern();
                                match draft.cutter {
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
                                let result = pattern.generate(&draft.source);
                                let fits = result.as_ref().is_ok_and(|p| total - 1 + p.len() <= LIMIT);
                                if let Err(err) = &result { ui.weak(*err); }
                                if result.is_ok() && !fits {
                                    ui.weak(format!("This cut exceeds the {LIMIT}-actor scene limit."));
                                }
                                if !draft.source.keys.is_empty() {
                                    ui.weak("The source's animation track will not be copied to the pieces.");
                                }
                                if ui.add_enabled(fits, Button::new("Apply Fracture").fill(ACTIVE)).clicked() {
                                    *action = Some(Action::ApplyFracture(pattern));
                                }
                                ui.weak("Apply replaces the source with dynamic pieces. Undo restores it.");
                            });
                            section(ui, "Level Statistics", |ui| {
                                let pieces = state.draft.as_ref().and_then(|d| d.pattern().generate(&d.source).ok()).unwrap_or_default();
                                Grid::new("fracture-stats").striped(true).show(ui, |ui| {
                                    for field in ["Level", "Pieces", "Colliders"] { ui.strong(field); }
                                    ui.end_row();
                                    ui.label("1");
                                    ui.label(pieces.len().to_string());
                                    ui.label(pieces.len().to_string());
                                    ui.end_row();
                                });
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
    }
}

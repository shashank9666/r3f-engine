use super::*;
use crate::landscape::Brush;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Selection,
    Landscape,
    Foliage,
    Modeling,
    Fracture,
    Animation,
}

impl Mode {
    pub(super) const ALL: [Self; 6] = [
        Self::Selection,
        Self::Landscape,
        Self::Foliage,
        Self::Modeling,
        Self::Fracture,
        Self::Animation,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Selection => "Selection Mode",
            Self::Landscape => "Landscape Mode",
            Self::Foliage => "Foliage Mode",
            Self::Modeling => "Modeling Mode",
            Self::Fracture => "Fracture Mode",
            Self::Animation => "Animation Mode",
        }
    }

    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Selection => Icon::Select,
            Self::Landscape => Icon::World,
            Self::Foliage => Icon::Layers,
            Self::Modeling => Icon::Box,
            Self::Fracture => Icon::Grid,
            Self::Animation => Icon::Graph,
        }
    }

    fn brush_modes(self) -> &'static [Brush] {
        match self {
            Self::Landscape => &[
                Brush::Off,
                Brush::Raise,
                Brush::Lower,
                Brush::Smooth,
                Brush::Flatten,
            ],
            Self::Foliage => &[Brush::Off, Brush::PaintTrees, Brush::EraseTrees],
            _ => &[],
        }
    }
}

impl Editor {
    pub(super) fn editor_mode(&self) -> Mode {
        if self.workspace.mode != Mode::Selection {
            self.workspace.mode
        } else if self.landscape_panel {
            Mode::Landscape
        } else {
            Mode::Selection
        }
    }

    pub(super) fn set_editor_mode(&mut self, mode: Mode) {
        if self.editor_mode() != mode || !mode.brush_modes().contains(&self.brush) {
            self.brush = Brush::Off;
        }
        if mode != Mode::Fracture {
            self.workspace.fracture.close();
        }
        self.workspace.mode = mode;
        self.landscape_panel = !mode.brush_modes().is_empty();
        if mode == Mode::Animation {
            self.timeline_open = true;
        }
    }

    pub(crate) fn select_workspace(&mut self, slot: u8) {
        let mode = match slot {
            1 => Mode::Selection,
            2 => Mode::Landscape,
            3 => Mode::Foliage,
            5 => Mode::Modeling,
            6 => Mode::Fracture,
            8 => Mode::Animation,
            _ => return,
        };
        self.set_editor_mode(mode);
    }

    pub(crate) fn open_animation_workspace(&mut self) {
        self.set_editor_mode(Mode::Animation);
    }

    pub(crate) fn start_terrain_tool(&mut self) {
        self.brush = if self.editor_mode() == Mode::Foliage {
            Brush::PaintTrees
        } else {
            Brush::Raise
        };
    }

    pub(super) fn mode_panel(&mut self, ctx: &Context, action: &mut Option<Action>) {
        let mode = self.editor_mode();
        if mode == Mode::Selection {
            return;
        }
        if mode == Mode::Fracture {
            self.fracture_panel(ctx, action);
            return;
        }
        SidePanel::left("editor-mode-dock")
            .frame(Frame::NONE.fill(STRIP).inner_margin(10))
            .resizable(true)
            .default_width(230.)
            .width_range(170. ..=320.)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(6., 7.);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), Sense::hover());
                    glyph(ui.painter(), rect.center(), mode.icon(), TEXT);
                    ui.strong(mode.label());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, Icon::Close, "Return to Selection Mode", MUTED) {
                            self.set_editor_mode(Mode::Selection);
                        }
                    });
                });
                ui.separator();
                ScrollArea::vertical().id_salt("mode-tools").show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match mode {
                        Mode::Landscape | Mode::Foliage => self.terrain_tools(ui, mode, action),
                        Mode::Modeling => self.mesh_tools(ui, action),
                        Mode::Animation => {
                            ui.strong("Transform and rig animation");
                            ui.weak("Select an actor or rig joint, then set and retime keys in Sequencer.");
                            if ui.button(if self.timeline_open { "Hide Sequencer" } else { "Show Sequencer" }).clicked() {
                                self.timeline_open = !self.timeline_open;
                            }
                            if self.doc.scene.rig.is_none()
                                && ui.add_enabled(self.sim.is_none(), Button::new("Add Practice Rig")).clicked()
                            {
                                *action = Some(Action::AddPracticeRig);
                            }
                        }
                        Mode::Selection | Mode::Fracture => {}
                    }
                });
            });
    }

    fn terrain_tools(&mut self, ui: &mut Ui, mode: Mode, action: &mut Option<Action>) {
        let can_edit = self.sim.is_none() && !self.animation_preview && self.free_camera.is_none();
        if !can_edit {
            let (reason, label) = if self.sim.is_some() {
                ("Brushes edit the level, not the physics preview.", "Stop physics and edit")
            } else if self.animation_preview {
                ("Brushes are locked while previewing the sequence.", "Exit preview and edit")
            } else {
                ("Brushes are locked while piloting a shot.", "Eject camera and edit")
            };
            ui.weak(reason);
            if ui.button(label).clicked() {
                *action = Some(Action::EditTerrain);
            }
        }
        let mut imported = false;
        ui.add_enabled_ui(can_edit, |ui| {
            let Some(land) = &mut self.doc.scene.landscape else {
                if ui.button("Create Landscape").clicked() {
                    *action = Some(Action::CreateLandscape);
                }
                return;
            };
            if mode == Mode::Landscape {
                let id = ui.id().with("landscape-management-tab");
                let default_manage = !cfg!(feature = "capture")
                    || std::env::var_os("R3F_CAPTURE_LAND_SCULPT").is_none();
                let mut manage = ui.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(default_manage));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut manage, true, "Manage");
                    if ui.selectable_value(&mut manage, false, "Sculpt").clicked()
                        && self.brush == Brush::Off
                    {
                        self.brush = Brush::Raise;
                    }
                });
                ui.data_mut(|d| d.insert_temp(id, manage));
                ui.separator();
                if manage {
                    self.brush = Brush::Off;
                    ui.checkbox(&mut self.terrain_components, "Show Component Boundaries");
                    ui.label("Origin   X 0.0   Y 0.0   Z 0.0");
                    ui.strong("Map Size");
                    ui.horizontal_wrapped(|ui| {
                        for (label, width) in [("Small", 24.), ("Medium", 48.), ("Large", 96.)] {
                            if ui.small_button(label).on_hover_text(format!("{width:.0} × {width:.0} m")).clicked() {
                                land.size_m = width;
                                if land.depth_m.is_some() {
                                    land.depth_m = Some(width);
                                }
                                *action = Some(Action::FrameLandscape);
                            }
                        }
                    });
                    Grid::new("landscape-footprint").spacing(vec2(8., 7.)).show(ui, |ui| {
                        ui.label("Width (X)");
                        ui.add(DragValue::new(&mut land.size_m)
                            .range(crate::landscape::SIZE_RANGE).speed(0.5).suffix(" m"))
                            .on_hover_text("Physical footprint. Height samples and checker scale stay unchanged.");
                        ui.end_row();
                        ui.label("Depth (Z)");
                        let mut depth = land.footprint().y;
                        if ui.add(DragValue::new(&mut depth)
                            .range(crate::landscape::SIZE_RANGE).speed(0.5).suffix(" m"))
                            .on_hover_text("Editing depth unlocks the square footprint.")
                            .changed()
                        {
                            land.depth_m = Some(depth);
                        }
                        ui.end_row();
                    });
                    let mut square = land.depth_m.is_none();
                    if ui.checkbox(&mut square, "Lock square").changed() {
                        land.depth_m = if square { None } else { Some(land.size_m) };
                    }
                    let mut cliffs = land.cliff_depth_m.is_some();
                    if ui.checkbox(&mut cliffs, "Sharp cliff edges")
                        .on_hover_text("Add vertical, collidable sides to the exact map perimeter. Does not change the sculpted top.")
                        .changed() {
                        land.cliff_depth_m = cliffs.then_some(3.);
                    }
                    if let Some(depth) = &mut land.cliff_depth_m {
                        ui.horizontal(|ui| {
                            ui.label("Cliff depth");
                            ui.add(DragValue::new(depth).range(crate::landscape::EDGE_DEPTH_RANGE)
                                .speed(0.15).suffix(" m"))
                                .on_hover_text("Depth below the lowest terrain sample.");
                        });
                    }
                    ui.separator();
                    let changed = ui
                        .horizontal(|ui| {
                            ui.label("Components");
                            let before = land.components;
                            ComboBox::from_id_salt("landscape-components")
                                .selected_text(format!("{} × {}", land.components, land.components))
                                .show_ui(ui, |ui| {
                                    for n in crate::landscape::COMPONENT_CHOICES {
                                        ui.selectable_value(
                                            &mut land.components,
                                            n,
                                            format!("{n} × {n}"),
                                        );
                                    }
                                });
                            before != land.components
                        })
                        .inner;
                    if changed && land.hlod_distance.is_none() {
                        land.hlod_distance = Some((land.size_m * 0.75).clamp(10., 200.));
                    }
                    ui.horizontal(|ui| {
                        ui.label("Component Width");
                        let count = land.tile_count() as f32;
                        let mut dim = land.component_size_m();
                        if ui.add(DragValue::new(&mut dim).range(*crate::landscape::SIZE_RANGE.start() / count ..= *crate::landscape::SIZE_RANGE.end() / count).speed(0.25).suffix(" m")).on_hover_text("Size of one terrain component. Resizes the landscape without changing its height samples.").changed() {
                            land.set_component_size_m(dim);
                        }
                    });
                    let component_depth = land.footprint().y / land.tile_count() as f32;
                    if land.depth_m.is_some() {
                        ui.weak(format!("Component depth: {component_depth:.2} m"));
                    }
                    let sample = land.footprint() / (crate::landscape::SIDE - 1) as f32;
                    ui.weak(format!("Sample spacing: {:.2} × {:.2} m", sample.x, sample.y));
                    let quads = (crate::landscape::SIDE - 1) / land.tile_count();
                    ui.weak(format!("{quads} × {quads} quads per component"));
                    ui.weak(format!(
                        "{} × {} height samples",
                        crate::landscape::SIDE,
                        crate::landscape::SIDE
                    ));
                    if let Some(distance) = &mut land.hlod_distance {
                        ui.horizontal(|ui| {
                            ui.label("Proxy Distance");
                            ui.add(
                                DragValue::new(distance)
                                    .range(10. ..=200.)
                                    .speed(0.4)
                                    .suffix(" m"),
                            );
                        });
                    }
                    if ui.button("Frame Landscape").clicked() {
                        *action = Some(Action::FrameLandscape);
                    }
                    ui.separator();
                    if land.pale_basin {
                        CollapsingHeader::new("Terrain Surface").default_open(true).show(ui, |ui| {
                            Grid::new("terrain_surface_tile_controls").spacing(vec2(8.,7.)).show(ui, |ui| {
                                ui.label("Checker Width");
                                ui.add(DragValue::new(&mut land.surface.checker_size_m).range(crate::landscape::CHECK_SIZE_RANGE).speed(0.01).suffix(" m")).on_hover_text("Width of one checker square, independent of the terrain geometry.");
                                ui.end_row();
                                ui.label("Grid Spacing");
                                ui.add(DragValue::new(&mut land.surface.grid_step_m).range(crate::landscape::GRID_STEP_RANGE).speed(0.05).suffix(" m")).on_hover_text("Spacing of the editor grid shown with G.");
                                ui.end_row();
                                ui.label("Light Tile");
                                ui.color_edit_button_srgb(&mut land.surface.light_srgb);
                                ui.end_row();
                                ui.label("Dark Tile");
                                ui.color_edit_button_srgb(&mut land.surface.dark_srgb);
                                ui.end_row();
                            });
                            if ui.small_button("Reset Surface").clicked() { land.surface = Default::default(); }
                        });
                        ui.separator();
                    }
                    ui.strong("Heightmap");
                    if ui
                        .button("Import grayscale PNG…")
                        .on_hover_text("Replace heights; undo restores the previous heightmap")
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Grayscale PNG", &["png"])
                            .pick_file()
                        {
                            match crate::terrain_io::read_png(&path) {
                                Ok((heights, dims)) => {
                                    land.heights = heights;
                                    self.workspace.log(format!(
                                        "Imported {} × {} heightmap into the {} × {} native grid",
                                        dims[0],
                                        dims[1],
                                        crate::landscape::SIDE,
                                        crate::landscape::SIDE
                                    ));
                                    imported = true;
                                }
                                Err(error) => {
                                    rfd::MessageDialog::new()
                                        .set_title("Import Heightmap")
                                        .set_description(error)
                                        .show();
                                }
                            }
                        }
                    }
                    if ui.button("Export 16-bit PNG…").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("PNG Heightmap", &["png"])
                            .set_file_name("heightmap.png")
                            .save_file()
                        {
                            match crate::terrain_io::write_png(&path, &land.heights) {
                                Ok(()) => {
                                    self.workspace.log(format!("Exported {}", path.display()))
                                }
                                Err(error) => {
                                    rfd::MessageDialog::new()
                                        .set_title("Export Heightmap")
                                        .set_description(error)
                                        .show();
                                }
                            }
                        }
                    }
                    return;
                }
            }
            if mode == Mode::Landscape {
                use crate::landscape::Falloff;
                ui.horizontal_wrapped(|ui| {
                    for (tool,label) in [(Brush::Raise,"Sculpt"),(Brush::Lower,"Erase"),(Brush::Smooth,"Smooth"),(Brush::Flatten,"Flatten"),(Brush::Off,"Select")] {
                        ui.selectable_value(&mut self.brush, tool, label);
                    }
                });
                ui.separator();
                CollapsingHeader::new("Tool Settings").default_open(true).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Tool Strength");
                        ui.add(DragValue::new(&mut self.brush_strength).range(0.01..=1.).speed(0.01).fixed_decimals(2));
                    });
                });
                CollapsingHeader::new("Brush Settings").default_open(true).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Brush Radius");
                        ui.add(DragValue::new(&mut self.brush_radius).range(0.25..=256.).speed(0.1).suffix(" m"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Brush Falloff");
                        ui.add(DragValue::new(&mut self.brush_feather).range(0. ..=1.).speed(0.02).fixed_decimals(2));
                    });
                    ui.horizontal_wrapped(|ui| {
                        for profile in Falloff::ALL {
                            ui.selectable_value(&mut self.brush_falloff, profile, profile.label());
                        }
                    });
                    ui.add_enabled_ui(matches!(self.brush, Brush::Raise | Brush::Lower), |ui| {
                        ui.checkbox(&mut self.brush_clay, "Use Clay Brush").on_hover_text("Build toward the local surface plane instead of freely raising or lowering peaks.");
                    });
                    ui.checkbox(&mut self.brush_hold, "Apply Without Moving");
                });
                return;
            }
            ui.strong(if mode == Mode::Foliage {
                "Paint foliage"
            } else {
                "Sculpt terrain"
            });
            for &brush in mode.brush_modes() {
                let label = if brush == Brush::Off {
                    "Select (no brush)"
                } else {
                    brush.label()
                };
                ui.selectable_value(&mut self.brush, brush, label);
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Radius");
                ui.add(
                    DragValue::new(&mut self.foliage_radius)
                        .range(1.0..=12.0)
                        .speed(0.1)
                        .suffix(" m"),
                );
            });
            ui.weak(format!("{} trees", land.trees.len()));
        });
        if imported {
            self.fresh_key_edit();
        }
    }

    fn mesh_tools(&self, ui: &mut Ui, action: &mut Option<Action>) {
        if self.sim.is_some() {
            ui.weak("Modeling changes the level, not the physics preview.");
            if ui.button("Stop physics and edit").clicked() {
                *action = Some(Action::Stop);
            }
            return;
        }
        if self.doc.scene.objects.len() >= LIMIT {
            ui.weak(format!("Level has {LIMIT} actors. Make room for a new actor before splitting or mirroring."));
            return;
        }
        let candidates = self.doc.scene.objects.iter().enumerate()
            .filter(|(i, _)| !self.workspace.hidden.contains(i));
        let selected = candidates.clone().find(|(i, _)| Some(*i) == self.doc.selected);
        if let Some((_, object)) = selected {
            ui.label(&object.name);
        } else {
            ui.weak("Choose an actor from a tool below, or select one in the viewport.");
        }
        let can_use = |object: &crate::scene::Object, axis, mirror| {
            if mirror { object.volume.is_none() } else {
                crate::mesh_ops::split_box(object, axis, 0.5).is_ok()
            }
        };
        for (title, mirror) in [("Split Box (Local)", false), ("Mirror Duplicate (World)", true)] {
            ui.separator();
            ui.strong(title);
            if !mirror {
                ui.weak("Splitting replaces the actor. Its keys are not copied to the halves.");
            }
            for (axis, name) in ["X", "Y", "Z"].into_iter().enumerate() {
                let label = format!("{} {name}", if mirror { "Mirror" } else { "Split" });
                if let Some((index, _)) = selected.filter(|(_, object)| can_use(object, axis, mirror)) {
                    if ui.button(&label).clicked() {
                        *action = Some(Action::ModelActor { index, axis, mirror });
                    }
                } else {
                    ui.menu_button(label, |ui| {
                        let mut any = false;
                        ScrollArea::vertical().max_height(220.).show(ui, |ui| {
                            for (index, object) in candidates.clone().filter(|(_, object)| can_use(object, axis, mirror)) {
                                any = true;
                                if ui.button(&object.name).clicked() {
                                    *action = Some(Action::ModelActor { index, axis, mirror });
                                    ui.close_menu();
                                }
                            }
                        });
                        if !any {
                            ui.weak(if mirror {
                                "No visible mesh actors to mirror."
                            } else {
                                "No visible intact box can be split along this axis."
                            });
                            if ui.button("Add a Box").clicked() {
                                *action = Some(Action::Add(Primitive::Box));
                                ui.close_menu();
                            }
                        }
                    });
                }
            }
        }
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_modeling_access(&mut self) {
        self.select_workspace(5);
        self.doc.selected = None;
        let before = self.doc.scene.clone();
        let index = before.objects.iter().position(|object| crate::mesh_ops::split_box(object, 0, 0.5).is_ok())
            .expect("fixture contains a box");
        self.action(Action::Step);
        self.action(Action::ModelActor { index, axis: 0, mirror: false });
        assert_eq!(self.doc.scene, before);
        self.action(Action::EditTerrain);
        assert!(self.sim.is_none() && !self.animation_preview);
        self.free_camera = Some(self.camera);
        self.animation_preview = true;
        self.action(Action::EditTerrain);
        assert!(self.free_camera.is_none() && !self.animation_preview);
        self.workspace.hidden.insert(index);
        self.action(Action::ModelActor { index, axis: 0, mirror: false });
        assert_eq!(self.doc.scene, before);
        self.workspace.hidden.remove(&index);
        self.action(Action::ModelActor { index, axis: 0, mirror: false });
        assert_eq!(self.doc.scene.objects.len(), before.objects.len() + 1);
        assert!(self.doc.scene.objects.last().unwrap().name.ends_with(" - B"));
        self.action(Action::Undo);
        assert_eq!(self.doc.scene, before);
        assert!(self.doc.selected.is_none());
        self.action(Action::ModelActor { index, axis: 0, mirror: true });
        assert_eq!(self.doc.scene.objects[index], before.objects[index]);
        assert!(self.doc.scene.objects.last().unwrap().name.ends_with(" - Mirror"));
        self.doc.scene.validate().unwrap();
        self.action(Action::Undo);
        assert_eq!(self.doc.scene, before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foliage_and_landscape_expose_disjoint_edit_brushes() {
        assert!(Mode::Landscape.brush_modes().contains(&Brush::Smooth));
        assert!(Mode::Foliage.brush_modes().contains(&Brush::PaintTrees));
        assert!(Mode::Landscape
            .brush_modes()
            .iter()
            .filter(|&&brush| brush != Brush::Off)
            .all(|brush| !Mode::Foliage.brush_modes().contains(brush)));
    }
}

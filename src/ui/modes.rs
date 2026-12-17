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
                        Mode::Modeling | Mode::Fracture => self.mesh_tools(ui, mode, action),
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
                        Mode::Selection => {}
                    }
                });
            });
    }

    fn terrain_tools(&mut self, ui: &mut Ui, mode: Mode, action: &mut Option<Action>) {
        let can_edit = self.sim.is_none() && !self.animation_preview && self.free_camera.is_none();
        if !can_edit {
            ui.weak("Return to Edit to use brushes.");
        }
        ui.add_enabled_ui(can_edit, |ui| {
            let Some(land) = &mut self.doc.scene.landscape else {
                if ui.button("Create Landscape").clicked() {
                    *action = Some(Action::CreateLandscape);
                }
                return;
            };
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
                    DragValue::new(&mut self.brush_radius)
                        .range(1.0..=12.0)
                        .speed(0.1)
                        .suffix(" m"),
                );
            });
            if mode == Mode::Landscape {
                if let Some(distance) = &mut land.hlod_distance {
                    ui.horizontal(|ui| {
                        ui.label("HLOD distance");
                        ui.add(
                            DragValue::new(distance)
                                .range(10. ..=200.)
                                .speed(0.4)
                                .suffix(" m"),
                        );
                    });
                }
                ui.horizontal(|ui| {
                    ui.label("Strength");
                    ui.add(
                        DragValue::new(&mut self.brush_strength)
                            .range(0.1..=24.0)
                            .speed(0.1),
                    );
                });
            } else {
                ui.weak(format!("{} trees", land.trees.len()));
            }
        });
    }

    fn mesh_tools(&self, ui: &mut Ui, mode: Mode, action: &mut Option<Action>) {
        let selected = self
            .doc
            .selected
            .and_then(|i| self.doc.scene.objects.get(i));
        let edit = self.sim.is_none();
        let can_split = selected.is_some_and(|o| o.shape == Primitive::Box);
        match selected {
            Some(object) => {
                ui.label(&object.name);
            }
            None => {
                ui.weak("Select an actor in the viewport or Outliner.");
            }
        }
        let mut button = |ui: &mut Ui, label: &str, enabled, command| {
            if ui
                .add_enabled(edit && enabled, Button::new(label))
                .clicked()
            {
                *action = Some(command);
            }
        };
        if mode == Mode::Fracture {
            ui.strong("Box Fracture");
            ui.weak("Split a box into dynamic pieces.");
            button(
                ui,
                "Fracture into 8 pieces",
                can_split,
                Action::FractureBox([2; 3]),
            );
            button(
                ui,
                "Fracture into 12 pieces",
                can_split,
                Action::FractureBox([3, 2, 2]),
            );
        } else {
            ui.strong("Split Box (Local)");
            for (axis, name) in ["Split X", "Split Y", "Split Z"].into_iter().enumerate() {
                button(ui, name, can_split, Action::SplitBox(axis));
            }
            ui.separator();
            ui.strong("Mirror Duplicate (World)");
            for (axis, name) in ["Mirror X", "Mirror Y", "Mirror Z"].into_iter().enumerate() {
                button(ui, name, selected.is_some(), Action::MirrorObject(axis));
            }
        }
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

use super::*;

#[derive(Clone)]
struct Clipboard {
    actor: Object,
    cut: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    History,
    Preferences,
    Shortcuts,
}

#[derive(Default)]
pub(crate) struct Workspace {
    clipboard: Option<Clipboard>,
    panel: Option<Panel>,
    key_query: String,
}

impl Workspace {
    pub(crate) fn dialog_open(&self) -> bool {
        self.panel.is_some()
    }

    pub(crate) fn copy_actor(&mut self, actor: &Object, cut: bool) {
        self.clipboard = Some(Clipboard {
            actor: actor.clone(),
            cut,
        });
    }

    pub(crate) fn paste_actor(&mut self, scene: &crate::scene::Scene) -> Option<Object> {
        let source = self.clipboard.as_mut()?;
        let mut actor = source.actor.clone();
        // A cut keeps its original placement when pasted once. A later paste is a copy.
        if !source.cut || scene.objects.iter().any(|other| other == &actor) {
            let base: String = actor.name.chars().take(49).collect();
            let offset = actor.size[0] + 0.2;
            let mut number = 1;
            loop {
                actor.name = if number == 1 {
                    format!("{base} copy")
                } else {
                    format!("{base} copy {number}")
                };
                if !scene.objects.iter().any(|other| other.name == actor.name) {
                    break;
                }
                number += 1;
            }
            let delta = offset * number as f32;
            actor.position[0] = (actor.position[0] + delta).min(1000.);
            for key in &mut actor.keys {
                key.position[0] = (key.position[0] + delta).min(1000.);
            }
        }
        source.cut = false;
        if actor
            .blueprint
            .is_some_and(|id| scene.blueprints.class(id).is_none())
        {
            actor.blueprint = None;
        }
        Some(actor)
    }
}

// The window integration may send both a clipboard event and a key for one chord.
// Return one action, and call this only when egui has no keyboard-focused widget.
pub(crate) fn clipboard_action(input: &InputState) -> Option<Action> {
    for event in &input.events {
        match event {
            Event::Cut => return Some(Action::Cut),
            Event::Copy => return Some(Action::Copy),
            Event::Paste(_) => return Some(Action::Paste),
            _ => {}
        }
    }
    if input.modifiers.command && !input.modifiers.alt && !input.modifiers.shift {
        for (key, action) in [
            (Key::X, Action::Cut),
            (Key::C, Action::Copy),
            (Key::V, Action::Paste),
        ] {
            if input.key_pressed(key) {
                return Some(action);
            }
        }
    }
    None
}

impl super::Workspace {
    pub(crate) fn open_edit_preferences(&mut self) {
        self.edit.panel = Some(Panel::Preferences);
    }

    pub(crate) fn open_edit_shortcuts(&mut self) {
        self.edit.panel = Some(Panel::Shortcuts);
        self.edit.key_query.clear();
    }

    pub(crate) fn open_edit_project_settings(&mut self) {
        self.edit.panel = None;
        self.mesh_inspector.open = false;
        self.show_dock = true;
        self.show_details = true;
        self.world = true;
        self.post_tab = false;
        self.details_query.clear();
    }
}

impl Editor {
    pub(super) fn edit_menu(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        let edit = self.sim.is_none();
        let picked = self.doc.selected.is_some();
        let room = self.doc.scene.objects.len() < LIMIT;
        item(
            ui,
            q,
            "Undo     Ctrl+Z",
            Action::Undo,
            edit && self.can_undo(),
        );
        item(
            ui,
            q,
            "Redo     Ctrl+Y",
            Action::Redo,
            edit && self.can_redo(),
        );
        if ui.button("Undo History").clicked() {
            self.workspace.edit.panel = Some(Panel::History);
            ui.close_menu();
        }
        ui.separator();
        item(ui, q, "Cut       Ctrl+X", Action::Cut, edit && picked);
        item(ui, q, "Copy      Ctrl+C", Action::Copy, edit && picked);
        item(
            ui,
            q,
            "Paste     Ctrl+V",
            Action::Paste,
            edit && room && self.workspace.edit.clipboard.is_some(),
        );
        item(
            ui,
            q,
            "Duplicate   Ctrl+D",
            Action::Duplicate,
            edit && picked && room,
        );
        item(ui, q, "Delete      Del", Action::Delete, edit && picked);
        ui.separator();
        item(
            ui,
            q,
            "Editor Preferences…   Ctrl+Alt+E",
            Action::OpenEditPreferences,
            true,
        );
        item(
            ui,
            q,
            "Keyboard Shortcuts…   Ctrl+Alt+K",
            Action::OpenEditShortcuts,
            true,
        );
        item(
            ui,
            q,
            "Project Settings…   Ctrl+Alt+P",
            Action::OpenEditProjectSettings,
            true,
        );
    }

    pub(super) fn edit_dialog(&mut self, ctx: &Context, q: &mut Option<Action>) {
        let Some(panel) = self.workspace.edit.panel else {
            return;
        };
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.workspace.edit.panel = None;
            return;
        }
        let mut open = true;
        let title = match panel {
            Panel::History => "Undo History",
            Panel::Preferences => "Editor Preferences",
            Panel::Shortcuts => "Keyboard Shortcuts",
        };
        Window::new(title)
            .open(&mut open)
            .default_width(420.)
            .show(ctx, |ui| match panel {
                Panel::History => self.edit_history(ui, q),
                Panel::Preferences => {
                    ui.label("Viewport preferences for this editor session");
                    ui.add(
                        Slider::new(&mut self.workspace.speed, 0.1..=3.)
                            .logarithmic(true)
                            .text("Camera speed"),
                    );
                    self.orbit_speed_control(ui);
                    ui.checkbox(&mut self.grid, "Show grid");
                    ui.checkbox(&mut self.workspace.show_axes, "Show viewport axes");
                    ui.checkbox(
                        &mut self.workspace.show_view_toolbar,
                        "Show viewport toolbar",
                    );
                    ui.checkbox(&mut self.workspace.show_post, "Preview post processing");
                }
                Panel::Shortcuts => {
                    ui.add(
                        TextEdit::singleline(&mut self.workspace.edit.key_query)
                            .hint_text("Search commands or keys"),
                    );
                    let filter = self.workspace.edit.key_query.trim().to_lowercase();
                    ui.weak("Current editor bindings");
                    ScrollArea::vertical().max_height(310.).show(ui, |ui| {
                        Grid::new("edit-shortcut-list")
                            .striped(true)
                            .spacing([38., 4.])
                            .show(ui, |ui| {
                                for (label, key) in SHORTCUTS {
                                    if label.to_lowercase().contains(&filter)
                                        || key.to_lowercase().contains(&filter)
                                    {
                                        ui.label(*label);
                                        ui.monospace(*key);
                                        ui.end_row();
                                    }
                                }
                            });
                    });
                }
            });
        if !open {
            self.workspace.edit.panel = None;
        }
    }

    fn edit_history(&self, ui: &mut Ui, q: &mut Option<Action>) {
        let (undo, redo) = self.history();
        ui.label(format!(
            "{} earlier • {} later states",
            undo.len(),
            redo.len()
        ));
        let editable = self.sim.is_none();
        ScrollArea::vertical().max_height(300.).show(ui, |ui| {
            let mut row = |ui: &mut Ui, steps: i16, snap: &crate::editor::Snapshot| {
                let actor = snap.selected.and_then(|i| snap.scene.objects.get(i));
                let selected = actor.map_or("", |a| a.name.as_str());
                let step = if steps == 0 {
                    "Current".into()
                } else {
                    format!("{steps:+}")
                };
                let label = format!(
                    "{step}  |  {}  •  {} actors  {}",
                    snap.scene.name,
                    snap.scene.objects.len(),
                    selected
                );
                if ui
                    .add_enabled(editable && steps != 0, Button::new(label))
                    .clicked()
                {
                    *q = Some(Action::RestoreHistory(steps));
                }
            };
            for (i, snap) in redo.iter().enumerate() {
                row(ui, (redo.len() - i) as i16, snap);
            }
            row(ui, 0, &self.doc);
            for (i, snap) in undo.iter().enumerate().rev() {
                row(ui, -((undo.len() - i) as i16), snap);
            }
        });
    }
}

const SHORTCUTS: &[(&str, &str)] = &[
    ("New level", "Ctrl+N"),
    ("Open level", "Ctrl+O"),
    ("Save level", "Ctrl+S"),
    ("Save level as", "Ctrl+Shift+S"),
    ("Undo", "Ctrl+Z"),
    ("Redo", "Ctrl+Y / Ctrl+Shift+Z"),
    ("Cut actor", "Ctrl+X"),
    ("Copy actor", "Ctrl+C"),
    ("Paste actor", "Ctrl+V"),
    ("Duplicate actor", "Ctrl+D"),
    ("Delete actor or selected timeline keys", "Del"),
    ("Select tool", "Q"),
    ("Move tool", "W"),
    ("Rotate tool", "E"),
    ("Scale tool", "R"),
    ("Focus selection", "F"),
    ("Home view", "Home"),
    ("Toggle grid", "G"),
    ("Key transform", "K"),
    ("Play or pause", "Space"),
    ("Stop", "Esc"),
    ("Content Drawer", "Ctrl+Space"),
    ("Toggle viewport toolbar", "Ctrl+Shift+T"),
    ("Immersive viewport", "F11"),
    ("Help", "F1"),
    ("Editor Preferences", "Ctrl+Alt+E"),
    ("Keyboard Shortcuts", "Ctrl+Alt+K"),
    ("Project Settings", "Ctrl+Alt+P"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_clipboard_copy_keeps_source_and_cut_preserves_transform() {
        let mut scene = crate::scene::Scene::example();
        let original = scene.objects[0].clone();
        let mut edit = Workspace::default();
        edit.copy_actor(&original, false);
        let pasted = edit.paste_actor(&scene).unwrap();
        assert_ne!(pasted.position, original.position);
        assert_ne!(pasted.name, original.name);
        assert_eq!(scene.objects[0], original);
        edit.copy_actor(&original, true);
        scene.objects.remove(0);
        assert_eq!(edit.paste_actor(&scene), Some(original.clone()));
        scene.objects.push(original.clone());
        assert_ne!(edit.paste_actor(&scene), Some(original));
    }

    #[test]
    fn edit_clipboard_event_maps_to_single_action() {
        let ctx = Context::default();
        let mut input = RawInput::default();
        input.events.push(Event::Paste("text".into()));
        let _ = ctx.run(input, |ctx| {
            assert!(matches!(ctx.input(clipboard_action), Some(Action::Paste)));
        });
    }
}

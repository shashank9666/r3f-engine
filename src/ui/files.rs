use super::{Action, Editor, MUTED};
use eframe::egui::{self, Button, Id, RichText, TextEdit, Ui};
use std::path::PathBuf;

#[derive(Clone, Copy)]
struct Row(&'static str, &'static str, Action, bool);

fn matches(query: &str, label: &str) -> bool {
    let label = label.to_lowercase();
    query.split_whitespace().all(|word| label.contains(word))
}

fn row(ui: &mut Ui, q: &mut Option<Action>, Row(label, shortcut, action, enabled): Row) {
    if ui
        .add_enabled(enabled, Button::new(label).shortcut_text(shortcut))
        .clicked()
    {
        *q = Some(action);
        ui.close_menu();
    }
}

fn heading(ui: &mut Ui, label: &str) {
    ui.separator();
    ui.label(RichText::new(label).small().strong().color(MUTED));
}

fn group(ui: &mut Ui, q: &mut Option<Action>, query: &str, name: &str, commands: &[Row]) {
    if commands.iter().any(|r| matches(query, r.0)) {
        heading(ui, name);
        for &item in commands.iter().filter(|r| matches(query, r.0)) {
            row(ui, q, item);
        }
    }
}

fn recent(
    ui: &mut Ui,
    q: &mut Option<Action>,
    query: &str,
    title: &'static str,
    paths: &[PathBuf],
    action: impl Fn(u8) -> Action,
    edit: bool,
) {
    let found = |path: &PathBuf| matches(query, &format!("{title} {}", path.display()));
    if !matches(query, title) && !paths.iter().any(found) {
        return;
    }
    ui.add_enabled_ui(edit, |ui| {
        ui.menu_button(title, |ui| {
            if paths.is_empty() {
                ui.weak("No recent entries");
            }
            for (i, path) in paths.iter().enumerate().filter(|(_, p)| found(p)) {
                let name = path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy();
                let parent = path
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|p| p.to_string_lossy());
                let label =
                    parent.map_or_else(|| name.to_string(), |folder| format!("{folder} / {name}"));
                if ui
                    .button(label)
                    .on_hover_text(path.display().to_string())
                    .clicked()
                {
                    *q = Some(action(i as u8));
                    ui.close_menu();
                }
            }
        });
    });
}

impl Editor {
    pub(super) fn file_menu(&self, ui: &mut Ui, q: &mut Option<Action>) {
        use Action::*;
        ui.set_min_width(300.);
        let id = Id::new("file-menu-search");
        let mut search = ui.data_mut(|d| d.get_temp::<String>(id).unwrap_or_default());
        if ui
            .add(
                TextEdit::singleline(&mut search)
                    .hint_text("Search File commands")
                    .desired_width(288.),
            )
            .changed()
        {
            ui.data_mut(|d| d.insert_temp(id, search.clone()));
        }
        let query = search.to_lowercase();
        let edit = self.sim.is_none();
        egui::ScrollArea::vertical()
            .max_height(560.)
            .show(ui, |ui| {
                group(
                    ui,
                    q,
                    &query,
                    "OPEN",
                    &[
                        Row("New Level...", "Ctrl+N", New, edit),
                        Row("Open Level...", "Ctrl+O", Open, edit),
                    ],
                );
                recent(
                    ui,
                    q,
                    &query,
                    "Recent Levels",
                    self.files.level.paths(),
                    RecentLevel,
                    edit,
                );
                if matches(&query, "Open Asset Content Drawer") {
                    row(
                        ui,
                        q,
                        Row("Open Asset...", "Ctrl+P", OpenContentDrawer, edit),
                    );
                }
                recent(
                    ui,
                    q,
                    &query,
                    "Recent Imported Assets",
                    self.files.imports.paths(),
                    RecentImport,
                    edit,
                );
                if matches(&query, "Sample Levels")
                    || matches(&query, "Drop Yard Motion Lab Landscape Lab Animation Lab")
                {
                    ui.menu_button("Sample Levels", |ui| {
                        for (label, action) in [
                            ("Drop Yard", Sample),
                            ("Motion Lab", MotionLab),
                            ("Landscape Lab", LandscapeLab),
                            ("Animation Lab", AnimationLab),
                        ] {
                            row(ui, q, Row(label, "", action, edit));
                        }
                    });
                }
                group(
                    ui,
                    q,
                    &query,
                    "SAVE",
                    &[
                        Row("Save Current Level", "Ctrl+S", Save, edit),
                        Row("Save Current Level As...", "Ctrl+Shift+S", SaveAs, edit),
                    ],
                );
                group(
                    ui,
                    q,
                    &query,
                    "IMPORT / EXPORT",
                    &[
                        Row(
                            "Import Into Level (R3F JSON)...",
                            "",
                            ImportNativeContent,
                            edit,
                        ),
                        Row("Export All (R3F JSON)...", "", ExportLevel(false), edit),
                        Row(
                            "Export Selected (R3F JSON)...",
                            "",
                            ExportLevel(true),
                            edit && self.doc.selected.is_some(),
                        ),
                    ],
                );
                group(
                    ui,
                    q,
                    &query,
                    "PROJECT",
                    &[
                        Row("New Project...", "", NewProject, true),
                        Row("Open Project...", "", OpenProject, edit),
                        Row(
                            "Open Current Project Directory",
                            "",
                            OpenProjectDirectory,
                            self.files.project_directory.is_some(),
                        ),
                    ],
                );
                recent(
                    ui,
                    q,
                    &query,
                    "Recent Projects",
                    &self.files.projects.paths,
                    RecentProject,
                    edit,
                );
                if matches(&query, "Exit") {
                    heading(ui, "EXIT");
                    if ui.button("Exit").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        ui.close_menu();
                    }
                }
            });
        if q.is_some() {
            ui.data_mut(|d| d.remove::<String>(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_search_matches_words_regardless_of_order() {
        assert!(matches("selected export", "Export Selected (R3F JSON)..."));
        assert!(!matches("zip", "Open Current Project Directory"));
    }
}

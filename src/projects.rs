//! Local project launcher; a project is a folder containing its initial scene.
use crate::scene::Scene;
use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

const SCENE_FILE: &str = "scene.json";
const DEFAULT_PROJECT_NAME: &str = "My Project";
const DEFAULT_PROJECTS_FOLDER: &str = "R3F Projects";
const ACCENT: Color32 = Color32::from_rgb(52, 129, 215);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Template {
    Basic,
    Blank,
}

impl Template {
    fn scene(self) -> Scene {
        match self {
            Self::Basic => Scene::basic_template(),
            Self::Blank => {
                let mut scene = Scene::example();
                scene.objects.clear();
                scene
            }
        }
    }
}

fn create_from_launcher(
    parent: &Path,
    default_root: &Path,
    name: &str,
    template: Template,
) -> Result<PathBuf, String> {
    if parent == default_root && !parent.exists() {
        // The default root is created lazily; never invent a custom location.
        std::fs::create_dir(parent)
            .or_else(|err| if parent.is_dir() { Ok(()) } else { Err(err) })
            .map_err(|err| format!("Could not create the R3F Projects folder: {err}"))?;
    }
    create_project(parent, name, template)
}

fn create_project(parent: &Path, name: &str, template: Template) -> Result<PathBuf, String> {
    let name = name.trim();
    let base = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if name.is_empty()
        || name.chars().count() > 64
        || name.ends_with('.')
        || name
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        || matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || ["COM", "LPT"].iter().any(|p| {
            base.strip_prefix(p).is_some_and(|x| {
                x.len() == 1 && x.as_bytes()[0].is_ascii_digit() || matches!(x, "¹" | "²" | "³")
            })
        })
    {
        return Err(
            "Enter a valid project folder name (without slashes or reserved names).".into(),
        );
    }
    if !parent.is_dir() {
        return Err("Choose an existing location for the new project folder.".into());
    }
    let folder = parent.join(name);
    std::fs::create_dir(&folder).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!("'{name}' already exists at that location. Nothing was overwritten.")
        } else {
            format!("Could not create project folder: {e}")
        }
    })?;
    let path = folder.join(SCENE_FILE);
    let result = (|| {
        let mut scene = template.scene();
        scene.name = name.into();
        scene.validate()?;
        let data = serde_json::to_vec_pretty(&scene).map_err(|e| e.to_string())?;
        let mut tmp = tempfile::NamedTempFile::new_in(&folder).map_err(|e| e.to_string())?;
        tmp.write_all(&data).map_err(|e| e.to_string())?;
        tmp.as_file().sync_all().map_err(|e| e.to_string())?;
        tmp.persist_noclobber(&path).map_err(|e| e.to_string())?;
        Ok::<(), String>(())
    })();
    if let Err(e) = result {
        // Only undo our just-created directory if it is still empty.
        let _ = std::fs::remove_dir(&folder);
        return Err(format!("Could not save the new project: {e}"));
    }
    Ok(path)
}

pub(crate) fn scene_path(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join(SCENE_FILE)
    } else {
        path.to_owned()
    }
}

fn validated_path(raw: &Path) -> Result<PathBuf, String> {
    let path = scene_path(raw);
    Scene::load(&path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    // Do not store extended-length Windows path prefixes in launcher labels or input.
    if path.is_absolute() {
        Ok(path)
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .map_err(|e| e.to_string())
    }
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Recent {
    pub(crate) paths: Vec<PathBuf>,
}

impl Recent {
    fn path() -> Option<PathBuf> {
        let root = if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA")
        } else {
            std::env::var_os("XDG_DATA_HOME").or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local/share").into_os_string())
            })
        }?;
        Some(
            PathBuf::from(root)
                .join("R3F Engine")
                .join("recent-projects.json"),
        )
    }

    pub(crate) fn load() -> Self {
        Self::path()
            .and_then(|path| {
                (std::fs::metadata(&path).ok()?.len() <= 256 * 1024)
                    .then(|| std::fs::read(path).ok())
                    .flatten()
                    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            })
            .unwrap_or_default()
    }

    pub(crate) fn note(&mut self, path: PathBuf) {
        self.paths.retain(|p| p != &path);
        self.paths.insert(0, path);
        self.paths.truncate(24);
        if let Some(path) = Self::path() {
            let _ = self.save_to(&path);
        }
    }

    fn save_to(&self, path: &Path) -> std::io::Result<()> {
        let parent = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(parent)?;
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut tmp, self).map_err(std::io::Error::other)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path)?;
        Ok(())
    }
}

fn project_label(path: &Path) -> String {
    if path.file_name().is_some_and(|n| n == SCENE_FILE) {
        if let Some(folder) = path.parent().and_then(Path::file_name) {
            return folder.to_string_lossy().into_owned();
        }
    }
    path.file_stem()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

pub(crate) fn artwork(ui: &mut egui::Ui, extent: f32) {
    use egui::{pos2, vec2, Stroke};
    let (r, _) = ui.allocate_exact_size(vec2(extent, extent), egui::Sense::hover());
    let p = ui.painter();
    let at = |x: f32, y: f32| pos2(r.left() + x * extent, r.top() + y * extent);
    let c = Color32::from_rgb(225, 239, 253);
    let stroke = Stroke::new((extent / 31.).max(1.), c);
    for ((ax, ay), (bx, by)) in [
        ((0.50, 0.12), (0.86, 0.32)),
        ((0.86, 0.32), (0.86, 0.70)),
        ((0.86, 0.70), (0.50, 0.90)),
        ((0.50, 0.90), (0.14, 0.70)),
        ((0.14, 0.70), (0.14, 0.32)),
        ((0.14, 0.32), (0.50, 0.12)),
        ((0.14, 0.32), (0.50, 0.52)),
        ((0.86, 0.32), (0.50, 0.52)),
        ((0.50, 0.52), (0.50, 0.90)),
    ] {
        p.line_segment([at(ax, ay), at(bx, by)], stroke);
    }
    p.circle_filled(at(0.50, 0.52), extent * 0.055, ACCENT);
}

pub(crate) struct Manager {
    recent: Recent,
    create: bool,
    name: String,
    parent: String,
    default_root: PathBuf,
    template: Template,
    filter: String,
    open_path: String,
    selected: Option<PathBuf>,
    error: Option<String>,
}

impl Manager {
    pub(crate) fn new() -> Self {
        let parent = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let default_root = parent.join(DEFAULT_PROJECTS_FOLDER);
        Self {
            recent: Recent::load(),
            create: false,
            name: DEFAULT_PROJECT_NAME.into(),
            parent: default_root.to_string_lossy().into_owned(),
            default_root,
            template: Template::Basic,
            filter: String::new(),
            open_path: String::new(),
            selected: None,
            error: None,
        }
    }

    pub(crate) fn new_project() -> Self {
        Self { create: true, ..Self::new() }
    }

    pub(crate) fn show(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let mut open = None;
        egui::TopBottomPanel::top("launcher_top")
            .exact_height(35.)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(9.);
                    ui.label(RichText::new("R3F ENGINE  /  PROJECTS").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("×").on_hover_text("Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    let drag = ui.interact(
                        ui.max_rect().shrink2(egui::vec2(100., 1.)),
                        egui::Id::new("launcher_drag"),
                        egui::Sense::drag(),
                    );
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });
            });
        egui::SidePanel::left("launcher_nav")
            .exact_width(228.)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(25, 29, 35))
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(34.);
                    artwork(ui, 78.);
                    ui.label(RichText::new("R3F Engine").size(24.));
                    ui.add_space(34.);
                    if ui
                        .add_sized(
                            [198., 32.],
                            egui::Button::new("+  New Project").fill(ACCENT),
                        )
                        .clicked()
                    {
                        self.create = true;
                        self.error = None;
                    }
                    if ui
                        .add_sized([198., 32.], egui::Button::new("Recent Projects"))
                        .clicked()
                    {
                        self.create = false;
                        self.error = None;
                    }
                });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.weak(concat!("VERSION ", env!("CARGO_PKG_VERSION")));
                });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(17, 20, 25))
                    .inner_margin(28),
            )
            .show(ctx, |ui| {
                ui.heading(
                    RichText::new(if self.create {
                        "Create a Project"
                    } else {
                        "Recent Projects"
                    })
                    .size(25.),
                );
                ui.add_space(12.);
                if self.create {
                    ui.label("Choose a template");
                    ui.horizontal(|ui| {
                        for (template, title, text) in [
                            (Template::Basic, "Basic", "Starter scene"),
                            (Template::Blank, "Blank", "Empty scene"),
                        ] {
                            ui.vertical(|ui| {
                                if ui
                                    .add_sized(
                                        [124., 70.],
                                        egui::Button::new(title)
                                            .selected(self.template == template),
                                    )
                                    .clicked()
                                {
                                    self.template = template;
                                }
                                ui.weak(text);
                            });
                        }
                    });
                    ui.add_space(17.);
                    ui.label("Project name");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.name)
                            .hint_text("Enter a project name"),
                    );
                    ui.label("Project location");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.parent)
                                .desired_width((ui.available_width() - 103.).max(140.)),
                        );
                        if ui.button("Browse…").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_directory(&self.parent)
                                .pick_folder()
                            {
                                self.parent = path.display().to_string();
                            }
                        }
                    });
                    ui.add_space(10.);
                    if ui
                        .add_enabled(
                            !self.name.trim().is_empty(),
                            egui::Button::new("Create").fill(ACCENT),
                        )
                        .clicked()
                    {
                        match create_from_launcher(
                            Path::new(self.parent.trim()),
                            &self.default_root,
                            &self.name,
                            self.template,
                        ) {
                            Ok(path) => open = Some(path),
                            Err(e) => self.error = Some(e),
                        }
                    }
                } else {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.filter)
                            .hint_text("Filter Projects…")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(8.);
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(24, 28, 35))
                        .corner_radius(6)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height((ui.available_height() - 100.).max(130.))
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let filtered = self.filter.to_lowercase();
                                    let mut count = 0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(8., 9.);
                                        for path in &self.recent.paths {
                                            let name = project_label(path);
                                            if !name.to_lowercase().contains(&filtered) {
                                                continue;
                                            }
                                            count += 1;
                                            ui.vertical(|ui| {
                                                let response = ui
                                                    .add_sized(
                                                        [130., 76.],
                                                        egui::Button::new(
                                                            egui::RichText::new(&name).strong(),
                                                        )
                                                        .selected(
                                                            self.selected.as_ref() == Some(path),
                                                        ),
                                                    )
                                                    .on_hover_text(path.display().to_string());
                                                if response.clicked() {
                                                    self.selected = Some(path.clone());
                                                    self.open_path = path.display().to_string();
                                                }
                                                if response.double_clicked() {
                                                    open = Some(path.clone());
                                                }
                                                ui.weak("R3F Project");
                                            });
                                        }
                                    });
                                    if count == 0 {
                                        ui.weak(if filtered.is_empty() {
                                    "No recent projects. Create one or open an existing scene."
                                } else { "No matching projects." });
                                    }
                                });
                        });
                    ui.add_space(12.);
                    ui.label("Project location");
                    ui.horizontal(|ui| {
                        let input = ui.add(
                            egui::TextEdit::singleline(&mut self.open_path)
                                .hint_text("Project folder or scene.json")
                                .desired_width((ui.available_width() - 147.).max(140.)),
                        );
                        if ui.button("Browse…").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("R3F scene", &["json"])
                                .pick_file()
                            {
                                self.open_path = path.display().to_string();
                                self.selected = None;
                            }
                        }
                        let enabled = !self.open_path.trim().is_empty();
                        if ui
                            .add_enabled(enabled, egui::Button::new("Open").fill(ACCENT))
                            .clicked()
                            || (enabled
                                && input.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            open = Some(PathBuf::from(self.open_path.trim()));
                        }
                    });
                }
                if let Some(error) = &self.error {
                    ui.add_space(8.);
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
            });
        if let Some(path) = open {
            return match validated_path(&path) {
                Ok(path) => {
                    self.recent.note(path.clone());
                    Some(path)
                }
                Err(e) => {
                    self.error = Some(e);
                    ctx.request_repaint();
                    None
                }
            };
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn launcher_prefills_the_default_name_and_root_and_creates_on_first_use() {
        let manager = Manager::new();
        assert_eq!(manager.name, "My Project");
        assert_eq!(
            Path::new(&manager.parent).file_name().unwrap(),
            "R3F Projects"
        );
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join(DEFAULT_PROJECTS_FOLDER);
        assert!(!root.exists());
        let scene = create_from_launcher(&root, &root, &manager.name, manager.template).unwrap();
        assert_eq!(scene, root.join(DEFAULT_PROJECT_NAME).join(SCENE_FILE));
        assert_eq!(Scene::load(&scene).unwrap().name, "My Project");
        let custom = dir.path().join("not-created");
        assert!(create_from_launcher(&custom, &root, &manager.name, Template::Basic).is_err());
        assert!(!custom.exists());
        assert!(create_from_launcher(&root, &root, &manager.name, Template::Basic).is_err());
    }

    #[test]
    fn blank_project_can_reopen_and_creation_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = create_project(dir.path(), "First Project", Template::Blank).unwrap();
        assert!(Scene::load(&path).unwrap().objects.is_empty());
        assert_eq!(validated_path(path.parent().unwrap()).unwrap(), path);
        let before = std::fs::read(&path).unwrap();
        assert!(create_project(dir.path(), "First Project", Template::Basic).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(create_project(dir.path(), "../escape", Template::Blank).is_err());
        assert!(create_project(dir.path(), "LPT1.txt", Template::Blank).is_err());
    }

    #[test]
    fn basic_template_and_recent_file_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = create_project(dir.path(), "First Project", Template::Basic).unwrap();
        let mut expected = Scene::basic_template();
        expected.name = "First Project".into();
        assert_eq!(Scene::load(&path).unwrap(), expected);
        let recent = Recent {
            paths: vec![path.clone()],
        };
        let index = dir.path().join("data").join("recents.json");
        recent.save_to(&index).unwrap();
        recent.save_to(&index).unwrap();
        let loaded: Recent = serde_json::from_slice(&std::fs::read(index).unwrap()).unwrap();
        assert_eq!(loaded.paths, vec![path]);
        assert_eq!(project_label(&loaded.paths[0]), "First Project");
    }
}

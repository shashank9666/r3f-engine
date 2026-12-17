use super::{error, Editor};
use crate::{projects, scene::Scene};
use rfd::FileDialog;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

const MAX_RECENT: usize = 12;

#[derive(Default)]
pub(crate) struct RecentLevels(Vec<PathBuf>);
impl RecentLevels {
    pub(crate) fn note(&mut self, path: PathBuf) {
        self.0.retain(|old| old != &path);
        self.0.insert(0, path);
        self.0.truncate(MAX_RECENT);
    }

    pub(super) fn get(&self, slot: u8) -> Option<PathBuf> {
        self.0.get(usize::from(slot)).cloned()
    }

    pub(crate) fn paths(&self) -> &[PathBuf] {
        &self.0
    }
}

pub(crate) struct Workspace {
    pub(crate) level: RecentLevels,
    pub(crate) imports: RecentLevels,
    pub(crate) projects: projects::Recent,
    pub(crate) project_directory: Option<PathBuf>,
}

impl Workspace {
    pub(super) fn new(path: Option<&Path>) -> Self {
        let mut level = RecentLevels::default();
        if let Some(path) = path {
            level.note(path.to_path_buf());
        }
        Self {
            level,
            imports: Default::default(),
            projects: projects::Recent::load(),
            project_directory: path.and_then(parent_directory),
        }
    }
}

fn parent_directory(path: &Path) -> Option<PathBuf> {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
}

fn selection_scene(scene: &Scene, index: usize) -> Result<Scene, String> {
    let actor = scene
        .objects
        .get(index)
        .ok_or("Select an actor to export.")?;
    let mut bundle = Scene::example();
    bundle.name = "Selected Actor".into();
    bundle.objects = vec![actor.clone()];
    bundle.blueprints = Default::default();
    if let Some(id) = actor.blueprint {
        let class = scene
            .blueprints
            .class(id)
            .ok_or("The actor's Blueprint class is missing.")?;
        bundle.blueprints.classes.push(class.clone());
    }
    bundle.validate()?;
    Ok(bundle)
}

fn save_export(scene: &Scene, destination: &Path) -> Result<(), String> {
    scene.validate()?;
    let data = serde_json::to_vec_pretty(scene).map_err(|e| e.to_string())?;
    if data.len() > 1024 * 1024 {
        return Err("The export exceeds the existing 1 MiB scene limit.".into());
    }
    let parent = parent_directory(destination).ok_or("The export needs a destination folder.")?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    tmp.write_all(&data).map_err(|e| e.to_string())?;
    tmp.as_file().sync_all().map_err(|e| e.to_string())?;
    tmp.persist_noclobber(destination)
        .map_err(|e| format!("Could not export to {}: {}", destination.display(), e.error))?;
    Ok(())
}

impl Editor {
    pub(super) fn open_level_path(&mut self, path: PathBuf, project: bool) {
        match Scene::load(&path) {
            Ok(scene) => {
                if self.confirm_discard() {
                    self.files.level.note(path.clone());
                    if project {
                        self.files.project_directory = parent_directory(&path);
                        self.files.projects.note(path.clone());
                    }
                    self.load(scene, Some(path));
                }
            }
            Err(e) => error(format!("Cannot open {}: {e}", path.display())),
        }
    }

    pub(super) fn import_actors_path(&mut self, path: PathBuf) {
        match Scene::load(&path)
            .and_then(|source| crate::content_merge::merge_actors(&self.doc.scene, source))
        {
            Ok(merged) => {
                let before = self.doc.clone();
                let first = self.doc.scene.objects.len();
                self.doc.scene = merged;
                self.doc.selected = Some(first);
                self.remember_sheet_edit(before);
                self.files.imports.note(path);
                self.workspace.log(format!(
                    "Imported {} actors.",
                    self.doc.scene.objects.len() - first
                ));
            }
            Err(e) => error(e),
        }
    }

    pub(super) fn export_level(&mut self, selected: bool) {
        let bundle;
        let scene = if selected {
            let Some(index) = self.doc.selected else {
                return;
            };
            match selection_scene(&self.doc.scene, index) {
                Ok(scene) => {
                    bundle = scene;
                    &bundle
                }
                Err(e) => {
                    error(e);
                    return;
                }
            }
        } else {
            &self.doc.scene
        };
        let name = if selected {
            "selected-actor.json"
        } else {
            "level-export.json"
        };
        let Some(path) = FileDialog::new()
            .set_title("Export to a new R3F JSON file")
            .set_file_name(name)
            .add_filter("R3F Level JSON", &["json"])
            .save_file()
        else {
            return;
        };
        match save_export(scene, &path) {
            Ok(()) => self.workspace.log(format!("Exported {}", path.display())),
            Err(e) => error(e),
        }
    }

    pub(super) fn spawn_project_manager(&self) {
        if let Err(e) =
            std::env::current_exe().and_then(|exe| Command::new(exe).arg("--new-project").spawn())
        {
            error(format!("Could not open the new-project window: {e}"));
        }
    }

    pub(super) fn open_project_directory(&self) {
        let Some(path) = &self.files.project_directory else {
            return;
        };
        if !path.is_dir() {
            error(format!(
                "Project directory no longer exists: {}",
                path.display()
            ));
            return;
        }
        let opener = if cfg!(windows) {
            "explorer.exe"
        } else if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        if let Err(e) = Command::new(opener).arg(path).spawn() {
            error(format!("Could not open the project directory: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_export_keeps_actor_and_blueprint_without_other_world_data() {
        let mut source = Scene::basic_template();
        let id = source
            .blueprints
            .create("Props", crate::blueprint::Kind::Actor, None)
            .unwrap();
        source.objects[0].blueprint = Some(id);
        let bundle = selection_scene(&source, 0).unwrap();
        assert_eq!(bundle.objects, vec![source.objects[0].clone()]);
        assert_eq!(bundle.blueprints.classes.len(), 1);
        assert!(bundle.blueprints.class(id).is_some());
        assert!(bundle.landscape.is_none());
        assert!(bundle.shot_camera.is_none());
        assert!(bundle.camera_keys.is_empty());
        let target = Scene::example();
        let count = target.objects.len();
        let merged = crate::content_merge::merge_actors(&target, bundle).unwrap();
        assert_eq!(merged.objects.len(), count + 1);
    }
    #[test]
    fn exported_copy_reopens_and_never_overwrites_existing_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("level.json");
        let scene = Scene::basic_template();
        save_export(&scene, &path).unwrap();
        assert!(Scene::load(&path).unwrap() == scene);
        let old = std::fs::read(&path).unwrap();
        assert!(save_export(&Scene::example(), &path).is_err());
        assert_eq!(std::fs::read(path).unwrap(), old);
    }
    #[test]
    fn recents_are_bounded_and_most_recent_first() {
        let mut list = RecentLevels::default();
        for i in 0..20 {
            list.note(format!("{i}.json").into());
        }
        list.note("14.json".into());
        assert_eq!(list.paths().len(), MAX_RECENT);
        assert_eq!(list.get(0).unwrap(), PathBuf::from("14.json"));
        assert_eq!(
            list.paths()
                .iter()
                .filter(|p| p.as_path() == Path::new("14.json"))
                .count(),
            1
        );
    }
}

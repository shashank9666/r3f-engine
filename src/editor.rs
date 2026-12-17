use crate::{
    camera::Camera,
    landscape::{Brush, Landscape, LandscapeMesh},
    physics::Simulation,
    render::{Renderer, Shading},
    scene::{Object, Scene, Shape, LIMIT},
    stage::FPS,
    viewport::AxisDrag,
};
use eframe::egui::{self, Context, Key};
use glam::{Vec2, Vec3};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::{path::PathBuf, sync::Arc};

pub(crate) mod files;
#[derive(Clone, PartialEq)]
pub struct Snapshot {
    pub scene: Scene,
    pub selected: Option<usize>,
}

pub struct Editor {
    pub workspace: crate::ui::Workspace,
    pub renderer: Arc<Renderer>,
    pub doc: Snapshot,
    pub camera: Camera,
    pub sim: Option<Simulation>,
    pub free_camera: Option<Camera>,
    pub pilot_moving: bool,
    pub timeline_open: bool,
    pub dope: crate::dope::Sheet,
    pub animation_preview: bool,
    pub animation_playing: bool,
    pub animation_frame: f32,
    pub grid: bool,
    pub terrain_components: bool,
    pub dragging: Option<AxisDrag>,
    pub snap: Option<f32>,
    pub shading: Shading,
    pub immersive: bool,
    pub(super) files: files::Workspace,
    pub path: Option<PathBuf>,
    saved: Scene,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    last_edit: f64,
    pub landscape_panel: bool,
    pub brush: Brush,
    pub brush_radius: f32,
    pub brush_strength: f32,
    pub brush_falloff: crate::landscape::Falloff,
    pub brush_feather: f32,
    pub brush_clay: bool,
    pub brush_hold: bool,
    pub foliage_radius: f32,
    landscape_cache: Option<(Landscape, Arc<LandscapeMesh>)>,
    landscape_stroke: Option<(Snapshot, f32, Vec2)>,
    landscape_dabbed: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    ExportLevel(bool),
    RecentLevel(u8),
    RecentProject(u8),
    RecentImport(u8),
    NewProject,
    OpenProject,
    OpenProjectDirectory,
    New,
    Open,
    Sample,
    MotionLab,
    LandscapeLab,
    AnimationLab,
    AddPracticeRig,
    CreateLandscape,
    OpenMaterial,
    SplitBox(usize),
    MirrorObject(usize),
    ModelActor { index: usize, axis: usize, mirror: bool },
    EditTerrain,
    Fracture([u8; 3]),
    ApplyFracture(crate::mesh_ops::Pattern, Option<f32>),
    ChooseFractureSource(usize),
    AddFractureSource(Shape),
    OpenMeshInspector,
    InspectActor { index: usize, material: bool },
    Save,
    SaveAs,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    RestoreHistory(i16),
    OpenEditPreferences,
    OpenEditShortcuts,
    OpenEditProjectSettings,
    Duplicate,
    Delete,
    Add(Shape),
    AddVolume(crate::volumes::Volume),
    Play,
    Stop,
    Step,
    Focus,
    FrameLandscape,
    SaveShotCamera,
    StorePlacementCamera,
    OpenContentDrawer,
    RunBuild(crate::ui::workspace_menus::BuildJob),
    ImportNativeContent,
    OpenPlacementTool(crate::ui::placement::ToolPage),
    OpenPlacementPanel,
    OpenLevelSequence,
    OpenCameraMove(crate::ui::placement::Motion),
    BakeCameraMove(crate::ui::placement::CameraMove),
    Projection(crate::camera::Projection),
    SaveBookmark(u8),
    JumpBookmark(u8),
    ClearBookmark(u8),
    PilotShotCamera,
    KeyTransform,
    DeleteDopeKeys,
    Home,
    Grid,
    GameView,
    ViewToolbar,
    SelectWorkspace(u8),
    Immersive,
    Shade(Shading),
}

fn error(text: String) {
    MessageDialog::new()
        .set_title("R3F Engine")
        .set_description(text)
        .set_level(rfd::MessageLevel::Error)
        .show();
}

impl Editor {
    pub fn new(renderer: Renderer, path: Option<PathBuf>) -> Self {
        let (scene, path) = match path {
            Some(path) => match Scene::load(&path) {
                Ok(scene) => (scene, Some(path)),
                Err(e) => {
                    error(e);
                    (Scene::example(), None)
                }
            },
            None => (Scene::example(), None),
        };
        let selected = (!scene.objects.is_empty()
            && scene.landscape.as_ref().is_none_or(|land| !land.pale_basin))
        .then_some(0);
        let landscape_panel = scene.landscape.is_some();
        let width = scene.landscape.as_ref().map_or(32., |land| land.footprint().max_element());
        let outdoor = scene
            .landscape
            .as_ref()
            .is_some_and(|land| land.hlod_distance.is_some());
        let grid = !scene.landscape.as_ref().is_some_and(|land| land.pale_basin);
        Self {
            files: files::Workspace::new(path.as_deref()),
            workspace: Default::default(),
            renderer: Arc::new(renderer),
            saved: scene.clone(),
            doc: Snapshot { scene, selected },
            camera: if outdoor {
                Self::outdoor_camera(width)
            } else {
                Camera::default()
            },
            sim: None,
            free_camera: None,
            pilot_moving: false,
            timeline_open: false,
            dope: crate::dope::Sheet::default(),
            animation_preview: false,
            animation_playing: false,
            animation_frame: 0.,
            grid,
            terrain_components: false,
            dragging: None,
            snap: None,
            shading: Shading::Lit,
            immersive: false,
            path,
            undo: vec![],
            redo: vec![],
            last_edit: f64::NEG_INFINITY,
            landscape_panel: landscape_panel && !outdoor,
            brush: Brush::Off,
            brush_radius: 20.48,
            brush_strength: 0.3,
            brush_falloff: Default::default(),
            brush_feather: 0.5,
            brush_clay: false,
            brush_hold: true,
            foliage_radius: 2.8,
            landscape_cache: None,
            landscape_stroke: None,
            landscape_dabbed: false,
        }
    }
    pub fn dirty(&self) -> bool {
        self.doc.scene != self.saved
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub(crate) fn history(&self) -> (&[Snapshot], &[Snapshot]) {
        (&self.undo, &self.redo)
    }

    fn confirm_discard(&self) -> bool {
        !self.dirty()
            || MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description("Discard unsaved changes to this scene?")
                .set_buttons(MessageButtons::YesNo)
                .show()
                == MessageDialogResult::Yes
    }

    fn outdoor_camera(width: f32) -> Camera {
        Camera {
            focus: Vec3::new(0., 1.0, 0.),
            pitch: 0.22,
            radius: (width * 0.93).clamp(6., 540.),
            ..Camera::default()
        }
    }

    fn load(&mut self, scene: Scene, path: Option<PathBuf>) {
        self.workspace.reset_scene();
        self.dope = crate::dope::Sheet::default();
        let width = scene.landscape.as_ref().map_or(32., |land| land.footprint().max_element());
        let outdoor = scene
            .landscape
            .as_ref()
            .is_some_and(|land| land.hlod_distance.is_some());
        self.landscape_panel = scene.landscape.is_some() && !outdoor;
        self.grid = !scene.landscape.as_ref().is_some_and(|land| land.pale_basin);
        self.terrain_components = false;
        self.brush = Brush::Off;
        self.landscape_cache = None;
        self.landscape_stroke = None;
        let selected = (!scene.objects.is_empty()
            && scene.landscape.as_ref().is_none_or(|land| !land.pale_basin))
        .then_some(0);
        self.saved = scene.clone();
        self.doc = Snapshot { scene, selected };
        self.path = path;
        self.camera = if outdoor {
            Self::outdoor_camera(width)
        } else {
            Camera::default()
        };
        self.sim = None;
        self.free_camera = None;
        self.pilot_moving = false;
        self.animation_preview = false;
        self.animation_playing = false;
        self.animation_frame = 0.;
        self.undo.clear();
        self.redo.clear();
        self.dragging = None;
        self.last_edit = f64::NEG_INFINITY;
    }

    fn save(&mut self, save_as: bool) {
        if let Err(e) = self.doc.scene.validate() {
            error(e);
            return;
        }
        let mut path = if save_as { None } else { self.path.clone() };
        if path.is_none() {
            path = FileDialog::new()
                .set_file_name("scene.json")
                .add_filter("R3F scene", &["json"])
                .save_file();
        }
        if let Some(path) = path {
            match self.doc.scene.save(&path) {
                Ok(()) => {
                    self.files.level.note(path.clone());
                    self.path = Some(path);
                    self.saved = self.doc.scene.clone();
                }
                Err(e) => error(e),
            }
        }
    }

    fn remember(&mut self, old: Snapshot) {
        if self.undo.len() >= 100 {
            self.undo.remove(0);
        }
        self.undo.push(old);
        self.redo.clear();
    }

    pub fn preview_frame(&self) -> Option<f32> {
        (self.sim.is_none() && self.animation_preview).then_some(self.animation_frame)
    }

    pub fn load_basic_template(&mut self) {
        self.load(Scene::basic_template(), None);
        self.landscape_panel = false;
    }

    pub fn load_animation_lab(&mut self) {
        self.load(Scene::animation_lab(), None);
        self.open_animation_workspace();
        self.dope.preview_shot = true;
        self.animation_preview = true;
        self.dope.span = self.animation_end();
    }

    pub fn animation_end(&self) -> u32 {
        self.doc
            .scene
            .objects
            .iter()
            .filter_map(|o| o.keys.last())
            .map(|k| k.frame)
            .chain(self.doc.scene.camera_keys.last().map(|k| k.frame))
            .chain(self.doc.scene.rig.as_ref().map(|rig| rig.last_frame()))
            .max()
            .unwrap_or(0)
            .max(60)
    }

    pub fn remember_sheet_edit(&mut self, before: Snapshot) {
        self.remember(before);
        self.last_edit = f64::NEG_INFINITY;
    }

    pub fn fresh_key_edit(&mut self) {
        self.last_edit = f64::NEG_INFINITY;
    }

    #[cfg(feature = "capture")]
    fn capture_ui_access(&mut self, check: &str) {
        let original = self.doc.scene.clone();
        self.doc.selected = None;

        self.action(Action::Step);
        assert!(self.sim.as_ref().is_some_and(|sim| sim.paused && sim.ticks == 1));
        self.action(Action::Step);
        assert!(self.sim.as_ref().is_some_and(|sim| sim.paused && sim.ticks == 2));
        self.action(Action::InspectActor { index: 0, material: false });
        assert!(!self.workspace.mesh_inspector.open && self.doc.selected.is_none());
        if check == "step" { return; }
        self.action(Action::Stop);
        assert!(self.sim.is_none());
        assert_eq!(self.doc.scene, original);

        self.action(Action::InspectActor { index: 0, material: false });
        assert!(self.workspace.mesh_inspector.open && self.doc.selected == Some(0));
        if check == "mesh" { return; }
        self.workspace.mesh_inspector.open = false;

        self.select_workspace(6);
        self.action(Action::ChooseFractureSource(0));
        assert!(self.fracture_draft_active());
        let expected = if self.doc.scene.objects[0].shape == Shape::Sphere { 8 } else { 12 };
        assert_eq!(self.fracture_preview().unwrap().len(), expected);
        self.doc.selected = None;
        self.workspace.fracture.close();
        self.action(Action::AddFractureSource(Shape::Sphere));
        assert_eq!(self.doc.scene.objects.len(), original.objects.len() + 1);
        assert_eq!(self.fracture_preview().unwrap().len(), 8);
        self.action(Action::Undo);
        assert_eq!(self.doc.scene, original);
        self.doc.selected = None;
        self.workspace.fracture.close();
    }

    fn start_simulation(&mut self) -> bool {
        if let Err(reason) = self.doc.scene.validate() {
            error(reason);
            return false;
        }
        self.eject();
        self.animation_playing = false;
        self.animation_preview = false;
        self.sim = Some(Simulation::new(&self.doc.scene));
        true
    }

    fn eject(&mut self) {
        if let Some(free) = self.free_camera.take() {
            self.camera = free;
        }
        self.pilot_moving = false;
    }

    pub fn commit_pilot(&mut self) {
        let camera = self.camera.saved();
        if self.doc.scene.shot_camera != Some(camera) {
            self.doc.scene.shot_camera = Some(camera);
            self.last_edit = f64::NEG_INFINITY;
        }
    }

    fn resync_pilot(&mut self) {
        if self.free_camera.is_some() {
            if let Some(camera) = self.doc.scene.shot_camera {
                self.camera = camera.into();
                self.pilot_moving = false;
            } else {
                self.eject();
            }
        }
    }

    pub fn focus_terrain_chunk(&mut self, center: Vec3) {
        self.eject();
        self.animation_playing = false;
        self.animation_preview = false;
        self.camera.focus = center;
        self.camera.radius = self.doc.scene.landscape.as_ref().map_or(13., |land| {
            (land.footprint().max_element() / land.tile_count() as f32 * 1.55).clamp(3., 550.)
        });
    }

    pub(crate) fn rebuild_landscape_mesh(&mut self) -> Option<Arc<LandscapeMesh>> {
        self.landscape_cache = None;
        self.landscape_mesh()
    }

    pub fn landscape_mesh(&mut self) -> Option<Arc<LandscapeMesh>> {
        let land = self.doc.scene.landscape.as_ref()?;
        if let Some((snapshot, mesh)) = &self.landscape_cache {
            if snapshot == land {
                return Some(mesh.clone());
            }
        }
        let mesh = Arc::new(land.mesh());
        self.landscape_cache = Some((land.clone(), mesh.clone()));
        Some(mesh)
    }

    pub fn current_brush_radius(&self) -> f32 {
        if matches!(self.brush, Brush::PaintTrees | Brush::EraseTrees) { self.foliage_radius } else { self.brush_radius }
    }

    pub fn brush_applies_without_moving(&self) -> bool {
        self.brush_hold && !matches!(self.brush, Brush::PaintTrees | Brush::EraseTrees)
    }

    pub fn has_landscape_stroke(&self) -> bool {
        self.landscape_stroke.is_some()
    }

    pub fn landscape_dab(&mut self, point: Vec3, duration: f32) {
        let radius = self.current_brush_radius();
        let xz = Vec2::new(point.x, point.z);
        let (_, height, last) = self
            .landscape_stroke
            .get_or_insert_with(|| (self.doc.clone(), point.y, xz));
        if let Some(land) = &mut self.doc.scene.landscape {
            let steps = ((last.distance(xz) / (radius * 0.34)).ceil() as usize).clamp(1, 24);
            let profile = crate::landscape::SculptProfile {
                falloff: self.brush_falloff,
                feather: self.brush_feather,
                clay: self.brush_clay,
            };
            for i in 1..=steps {
                let pos = last.lerp(xz, i as f32 / steps as f32);
                land.stamp(
                    self.brush,
                    pos,
                    radius,
                    5. * self.brush_strength * duration / steps as f32,
                    *height,
                    Some(profile),
                );
            }
            *last = xz;
            self.landscape_dabbed = true;
        }
    }

    pub fn finish_landscape_stroke(&mut self) {
        if let Some((old, _, _)) = self.landscape_stroke.take() {
            if old.scene != self.doc.scene {
                self.remember(old);
            }
        }
    }

    pub(crate) fn action(&mut self, action: Action) {
        self.finish_landscape_stroke();
        use Action::*;
        self.last_edit = f64::NEG_INFINITY;
        self.dragging = None;
        self.workspace.log(format!("{action:?}"));
        match action {
            Play => {
                if let Some(sim) = &mut self.sim {
                    sim.paused = !sim.paused;
                } else {
                    self.start_simulation();
                }
            }
            Stop | EditTerrain => {
                if matches!(action, EditTerrain) {
                    self.eject();
                }
                self.sim = None;
                self.animation_playing = false;
                self.animation_preview = false;
            }
            Step => {
                if self.sim.is_none() && !self.start_simulation() {
                    return;
                }
                if let Some(sim) = &mut self.sim {
                    sim.paused = true;
                    sim.tick();
                }
            }
            Home => {
                self.eject();
                self.camera = Camera::default();
            }
            Projection(projection) => {
                self.eject();
                self.animation_preview = false;
                self.animation_playing = false;
                self.camera.projection = projection;
            }
            JumpBookmark(slot) => {
                if let Some(bookmark) = self
                    .doc
                    .scene
                    .bookmarks
                    .iter()
                    .find(|mark| mark.slot == slot)
                    .copied()
                {
                    self.eject();
                    self.animation_preview = false;
                    self.animation_playing = false;
                    self.camera = bookmark.restore();
                }
            }
            OpenMeshInspector => self.open_mesh_inspector(),
            OpenMaterial => self.open_material(),
            InspectActor { index, material } => {
                if self.sim.is_none() && self.doc.scene.objects.get(index).is_some_and(|o| o.volume.is_none()) {
                    self.doc.selected = Some(index);
                    if material { self.open_material(); }
                    else { self.open_mesh_inspector(); }
                }
            }
            Grid => self.grid = !self.grid,
            ViewToolbar => self.workspace.show_view_toolbar = !self.workspace.show_view_toolbar,
            SelectWorkspace(slot) => self.select_workspace(slot),
            GameView => {
                self.workspace.game_view = !self.workspace.game_view;
                self.dragging = None;
            }
            Immersive => self.immersive = !self.immersive,
            Shade(mode) => self.shading = mode,
            FrameLandscape => {
                if let Some(land) = &self.doc.scene.landscape {
                    let footprint = land.footprint();
                    let top = land.heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                    let bottom = land.cliff_floor().unwrap_or_else(|| {
                        land.heights.iter().copied().fold(f32::INFINITY, f32::min)
                    });
                    let projection = self.camera.projection;
                    self.eject();
                    self.animation_playing = false;
                    self.animation_preview = false;
                    self.camera = Self::outdoor_camera(footprint.max_element());
                    self.camera.focus.y = (top + bottom) * 0.5;
                    let bounds = Vec3::new(footprint.x, top - bottom, footprint.y);
                    self.camera.radius = (bounds.length() * 1.48).clamp(10., 750.);
                    self.camera.pitch = 0.54;
                    self.camera.projection = projection;
                }
            }
            Focus => {
                self.eject();
                if let Some(i) = self.doc.selected {
                    let obj = &self.doc.scene.objects[i];
                    self.camera.focus = if let Some(sim) = &self.sim {
                        sim.model(i).w_axis.truncate()
                    } else {
                        obj.model_at(self.preview_frame()).w_axis.truncate()
                    };
                    self.camera.radius = (Vec3::from(obj.size).length() * 2.1).clamp(2., 380.);
                }
            }
            OpenPlacementPanel => self.open_placement(),
            OpenContentDrawer => self.content_from_placement(),
            RunBuild(job) => self.build_report(job),
            OpenPlacementTool(page) => self.open_placement_tool(page),
            OpenEditPreferences => self.workspace.open_edit_preferences(),
            OpenEditShortcuts => self.workspace.open_edit_shortcuts(),
            OpenEditProjectSettings => self.workspace.open_edit_project_settings(),
            _ if self.sim.is_some() => {}
            Save | SaveAs => self.save(matches!(action, SaveAs)),
            SaveBookmark(slot) => {
                if self.free_camera.is_some() || self.animation_preview {
                    return;
                }
                let mark = crate::camera::Bookmark::new(slot, self.camera);
                if !mark.valid() {
                    return;
                }
                let before = self.doc.clone();
                let marks = &mut self.doc.scene.bookmarks;
                match marks.binary_search_by_key(&slot, |mark| mark.slot) {
                    Ok(i) => marks[i] = mark,
                    Err(i) => marks.insert(i, mark),
                }
                if self.doc != before {
                    self.remember(before);
                }
            }
            ClearBookmark(slot) => {
                if let Ok(i) = self
                    .doc
                    .scene
                    .bookmarks
                    .binary_search_by_key(&slot, |mark| mark.slot)
                {
                    let before = self.doc.clone();
                    self.doc.scene.bookmarks.remove(i);
                    self.remember(before);
                }
            }
            ImportNativeContent => {
                if let Some(path) = FileDialog::new().add_filter("R3F Level JSON", &["json"]).pick_file() {
                    self.import_actors_path(path);
                }
            }
            ExportLevel(selected) => self.export_level(selected),
            RecentLevel(slot) => {
                if let Some(path) = self.files.level.get(slot) {
                    self.open_level_path(path, false);
                }
            }
            RecentProject(slot) => {
                if let Some(path) = self.files.projects.paths.get(usize::from(slot)).cloned() {
                    self.open_level_path(path, true);
                }
            }
            RecentImport(slot) => {
                if let Some(path) = self.files.imports.get(slot) {
                    self.import_actors_path(path);
                }
            }
            NewProject => self.spawn_project_manager(),
            OpenProject => {
                if let Some(folder) = FileDialog::new().set_title("Open R3F project folder").pick_folder() {
                    self.open_level_path(crate::projects::scene_path(&folder), true);
                }
            }
            OpenProjectDirectory => self.open_project_directory(),
            OpenLevelSequence => self.open_animation_workspace(),
            OpenCameraMove(motion) => self.queue_camera_motion(motion),
            BakeCameraMove(motion) => self.place_on_timeline(motion),
            StorePlacementCamera => {
                if self.camera.projection != crate::camera::Projection::Perspective { return; }
                if self.doc.scene.shot_camera.is_none() {
                    let before = self.doc.clone();
                    self.doc.scene.shot_camera = Some(self.camera.saved());
                    self.remember(before);
                } else {
                    self.workspace.log("Existing Shot Camera kept. Use Viewport > Save view as Shot Camera to replace it.".into());
                }
                self.open_animation_workspace();
            }
            SaveShotCamera => {
                if self.camera.projection != crate::camera::Projection::Perspective {
                    return;
                }
                let before = self.doc.clone();
                self.doc.scene.shot_camera = Some(self.camera.saved());
                if self.doc != before {
                    self.remember(before);
                }
            }
            PilotShotCamera => {
                if self.free_camera.is_some() {
                    self.eject();
                } else if let Some(camera) = self.doc.scene.shot_camera {
                    self.free_camera = Some(self.camera);
                    self.camera = camera.into();
                }
            }
            KeyTransform => {
                if let Some(index) = self.doc.selected {
                    if self.animation_playing || self.animation_preview {
                        return;
                    }
                    let before = self.doc.clone();
                    let frame = self.animation_frame.round() as u32;
                    let object = &mut self.doc.scene.objects[index];
                    if object.volume.is_some() {
                        self.workspace.log("Volumes are fixed in Play and cannot be keyframed.".into());
                        return;
                    }
                    {
                        if object.animate_in_physics
                            && object
                                .keys
                                .iter()
                                .any(|key| key.frame != frame && key.size != object.size)
                        {
                            self.workspace.log("Animated collider: key scale must stay constant. Use the same Size or disable Animate in Physics.".into());
                            return;
                        }
                        object.set_key(frame);
                        self.timeline_open = true;
                    }
                    if self.doc != before {
                        self.remember(before);
                    }
                }
            }
            DeleteDopeKeys => self.delete_sheet_selection(),
            Sample | MotionLab | LandscapeLab | AnimationLab => {
                if self.confirm_discard() {
                    match action {
                        MotionLab => self.load(Scene::motion_lab(), None),
                        LandscapeLab => self.load(Scene::landscape_lab(), None),
                        AnimationLab => self.load_animation_lab(),
                        _ => self.load(Scene::example(), None),
                    }
                }
            }
            Open => {
                if let Some(path) = FileDialog::new()
                    .add_filter("R3F scene", &["json"])
                    .pick_file()
                {
                    self.open_level_path(path, false);
                }
            }
            New => {
                if self.confirm_discard() {
                    let mut floor = Object::new(Shape::Box, 0, Vec3::NEG_Y * 0.25);
                    floor.name = "Ground".into();
                    floor.size = [14., 0.5, 10.];
                    floor.dynamic = false;
                    floor.color = [63, 80, 102];
                    self.load(
                        Scene {
                            version: 1,
                            name: "Untitled".into(),
                            objects: vec![floor],
                            blueprints: Default::default(),
                            gravity_y: None,
                            lighting: crate::stage::Lighting {
                                tone_mapping: crate::stage::ToneMap::Aces,
                                ..Default::default()
                            },
                            shot_camera: None,
                            bookmarks: Vec::new(),
                            landscape: None,
                            camera_keys: vec![],
                            rig: None,
                        },
                        None,
                    );
                }
            }
            RestoreHistory(steps) => {
                if self.sim.is_none() {
                    for _ in 0..steps.unsigned_abs() {
                        self.action(if steps < 0 { Undo } else { Redo });
                    }
                }
            }
            Cut | Copy => {
                if self.sim.is_none() {
                    if let Some(actor) = self
                        .doc
                        .selected
                        .and_then(|i| self.doc.scene.objects.get(i))
                    {
                        self.workspace.edit.copy_actor(actor, matches!(action, Cut));
                        if matches!(action, Cut) {
                            self.action(Delete);
                        }
                    }
                }
            }
            Paste => {
                if self.sim.is_none() && self.doc.scene.objects.len() < LIMIT {
                    if let Some(actor) = self.workspace.edit.paste_actor(&self.doc.scene) {
                        let old = self.doc.clone();
                        self.doc.selected = Some(self.doc.scene.objects.len());
                        self.doc.scene.objects.push(actor);
                        self.remember(old);
                    }
                }
            }
            Undo => {
                self.dope.selection.clear();
                self.workspace.hidden.clear();
                if let Some(prev) = self.undo.pop() {
                    if self.doc.scene.objects.len() != prev.scene.objects.len() {
                        self.workspace.clear_outliner_marks();
                    }
                    self.redo.push(std::mem::replace(&mut self.doc, prev));
                    self.resync_pilot();
                }
            }
            Redo => {
                self.dope.selection.clear();
                self.workspace.hidden.clear();
                if let Some(next) = self.redo.pop() {
                    if self.doc.scene.objects.len() != next.scene.objects.len() {
                        self.workspace.clear_outliner_marks();
                    }
                    self.undo.push(std::mem::replace(&mut self.doc, next));
                    self.resync_pilot();
                }
            }
            AddPracticeRig => {
                if self.doc.scene.rig.is_none() {
                    let before = self.doc.clone();
                    self.doc.scene.rig = Some(crate::rig::Rig::practice());
                    self.timeline_open = true;
                    self.dope.active = Some(crate::dope::Track::Joint(0));
                    self.remember(before);
                }
            }
            CreateLandscape => {
                if self.doc.scene.landscape.is_none() {
                    let before = self.doc.clone();
                    self.doc.scene.landscape = Some(Landscape::default());
                    self.remember(before);
                }
                self.landscape_panel = true;
                self.start_terrain_tool();
            }
            ChooseFractureSource(index) => { self.choose_fracture_source(index); }
            AddFractureSource(shape) => {
                if self.sim.is_none() && !self.animation_preview && self.free_camera.is_none()
                    && self.doc.scene.objects.len() < LIMIT && matches!(shape, Shape::Box | Shape::Sphere)
                {
                    self.action(Add(shape));
                    if let Some(index) = self.doc.selected {
                        self.choose_fracture_source(index);
                    }
                }
            }
            SplitBox(_) | MirrorObject(_) | ModelActor { .. } | Fracture(_) | ApplyFracture(..) => {
                if matches!(action, ApplyFracture(..))
                    && (!self.fracture_draft_active()
                        || self.animation_preview
                        || self.free_camera.is_some())
                {
                    return;
                }
                let index = match action {
                    ModelActor { index, .. } => Some(index),
                    _ => self.doc.selected,
                };
                let Some((index, object)) = index.and_then(|i| self.doc.scene.objects.get(i).map(|object| (i, object))) else {
                    return;
                };
                if matches!(action, ModelActor { .. }) && self.workspace.hidden.contains(&index) {
                    return;
                }
                let result = match action {
                    SplitBox(axis) | ModelActor { axis, mirror: false, .. } => {
                        crate::mesh_ops::split_box(object, axis, 0.5).map(Vec::from)
                    }
                    MirrorObject(axis) | ModelActor { axis, mirror: true, .. } => {
                        crate::mesh_ops::mirror_duplicate(object, axis).map(|o| vec![o])
                    }
                    Fracture(cells) => match object.shape {
                        Shape::Box => crate::mesh_ops::fracture_box(object, cells),
                        Shape::Sphere if cells == [2; 3] => {
                            crate::mesh_ops::fracture_sphere(object)
                        }
                        Shape::Sphere => Err("Sphere fracture uses the 8-piece curved split."),
                        _ => Err("These are already fracture pieces."),
                    },
                    ApplyFracture(pattern, _) => pattern.generate(object),
                    _ => unreachable!(),
                };
                let mut pieces = match result {
                    Ok(pieces) => pieces,
                    Err(message) => {
                        self.workspace.log(message.into());
                        return;
                    }
                };
                let replacing = !matches!(action, MirrorObject(_) | ModelActor { mirror: true, .. });
                let first = self.doc.scene.objects.len() - usize::from(replacing);
                if first + pieces.len() > LIMIT {
                    self.workspace.log(format!(
                        "This operation would exceed the {LIMIT}-actor scene limit."
                    ));
                    return;
                }
                if let ApplyFracture(_, Some(break_impulse)) = action {
                    let bond = crate::fracture_mesh::Bond {
                        group: self.doc.scene.next_fracture_group(), break_impulse,
                    };
                    if bond.valid() && pieces.iter().all(|piece| piece.fracture_mesh.is_some()) {
                        for piece in &mut pieces { piece.fracture_bond = Some(bond); }
                    }
                }
                let before = self.doc.clone();
                if replacing {
                    self.dope.active = None;
                    self.dope.selection.clear();
                    self.doc.scene.objects.remove(index);
                    self.workspace.object_removed(index);
                }
                self.doc.scene.objects.extend(pieces);
                if matches!(action, ApplyFracture(..)) {
                    self.workspace.fracture.close();
                }
                self.doc.selected = Some(first);
                self.animation_playing = false;
                self.animation_preview = false;
                self.remember(before);
            }
            Add(_) | AddVolume(_) | Duplicate | Delete => {
                let old = self.doc.clone();
                let objects = &mut self.doc.scene.objects;
                if objects.len() >= LIMIT && !matches!(action, Delete) {
                    return;
                }
                match action {
                    Add(shape) => {
                        let spawn = (self.camera.focus + Vec3::Y * 1.5)
                            .clamp(Vec3::splat(-1000.), Vec3::splat(1000.));
                        objects.push(Object::new(shape, objects.len() + 1, spawn));
                        self.doc.selected = Some(objects.len() - 1);
                    }
                    AddVolume(kind) => {
                        let spawn = (self.camera.focus + Vec3::Y * 1.5)
                            .clamp(Vec3::splat(-1000.), Vec3::splat(1000.));
                        objects.push(kind.make(objects.len() + 1, spawn));
                        self.doc.selected = Some(objects.len() - 1);
                    }
                    Duplicate => {
                        if let Some(i) = self.doc.selected {
                            let mut copy = objects[i].clone();
                            copy.fracture_bond = None;
                            copy.name =
                                format!("{} copy", copy.name.chars().take(59).collect::<String>());
                            let offset = copy.size[0] + 0.2;
                            copy.position[0] = (copy.position[0] + offset).min(1000.);
                            for key in &mut copy.keys {
                                key.position[0] = (key.position[0] + offset).min(1000.);
                            }
                            objects.push(copy);
                            self.doc.selected = Some(objects.len() - 1);
                        }
                    }
                    Delete => {
                        if let Some(i) = self.doc.selected {
                            self.dope.active = None;
                            self.dope.selection.clear();
                            self.workspace.object_removed(i);
                            objects.remove(i);
                            self.doc.selected = None;
                        }
                    }
                    _ => unreachable!(),
                }
                if old != self.doc {
                    self.remember(old);
                }
            }
        }
    }

    fn shortcut(&self, ctx: &Context) -> Option<Action> {
        if ctx.wants_keyboard_input() {
            return None;
        }
        use Action::*;
        ctx.input(|i| {
            if self.workspace.edit.dialog_open() && !i.modifiers.command {
                return None;
            }
            if self.workspace.mesh_inspector.open {
                if !i.modifiers.command { return None; }
                return if i.key_pressed(Key::S) {
                    Some(if i.modifiers.shift { SaveAs } else { Save })
                } else if i.key_pressed(Key::Z) {
                    Some(if i.modifiers.shift { Redo } else { Undo })
                } else if i.key_pressed(Key::Y) {
                    Some(Redo)
                } else { None };
            }
            if i.key_pressed(Key::F11) {
                return Some(Immersive);
            }
            if i.modifiers.alt && !i.modifiers.command {
                use crate::camera::Projection as P;
                for (key, standard, opposite) in [
                    (Key::G, P::Perspective, P::Perspective),
                    (Key::J, P::Top, P::Bottom),
                    (Key::K, P::Left, P::Right),
                    (Key::H, P::Front, P::Back),
                ] {
                    if i.key_pressed(key) {
                        return Some(Projection(if i.modifiers.shift {
                            opposite
                        } else {
                            standard
                        }));
                    }
                }
                for (key, mode) in [
                    (Key::Num2, Shading::Wireframe),
                    (Key::Num3, Shading::Unlit),
                    (Key::Num4, Shading::Lit),
                    (Key::Num5, Shading::Normals),
                ] {
                    if i.key_pressed(key) {
                        return Some(Shade(mode));
                    }
                }
                return None;
            }
            if i.modifiers.shift && !i.modifiers.command && !i.modifiers.alt {
                for (key, slot) in [
                    (Key::Num1, 1),
                    (Key::Num2, 2),
                    (Key::Num3, 3),
                    (Key::Num5, 5),
                    (Key::Num6, 6),
                    (Key::Num8, 8),
                ] {
                    if i.key_pressed(key) {
                        return Some(SelectWorkspace(slot));
                    }
                }
            }
            if self.sim.is_none() {
                if let Some(action) = crate::ui::edit_clipboard_action(i) {
                    return Some(action);
                }
            }
            if i.modifiers.command {
                if i.modifiers.alt {
                    return match () {
                        _ if i.key_pressed(Key::E) => Some(Action::OpenEditPreferences),
                        _ if i.key_pressed(Key::K) => Some(Action::OpenEditShortcuts),
                        _ if i.key_pressed(Key::P) => Some(Action::OpenEditProjectSettings),
                        _ => None,
                    };
                }
                if i.modifiers.shift && i.key_pressed(Key::T) {
                    return Some(ViewToolbar);
                }
                for (key, action) in [
                    (Key::N, New),
                    (Key::O, Open),
                    (Key::P, OpenContentDrawer),
                    (Key::S, if i.modifiers.shift { SaveAs } else { Save }),
                    (Key::D, Duplicate),
                    (Key::Z, if i.modifiers.shift { Redo } else { Undo }),
                    (Key::Y, Redo),
                ] {
                    if i.key_pressed(key) {
                        return Some(action);
                    }
                }
            } else {
                for (key, action) in [
                    (Key::Space, Play),
                    (Key::Escape, Stop),
                    (
                        Key::Delete,
                        if self.timeline_open && !self.dope.selection.is_empty() {
                            DeleteDopeKeys
                        } else {
                            Delete
                        },
                    ),
                    (Key::F, Focus),
                    (Key::Home, Home),
                    (Key::G, Grid),
                    (Key::K, KeyTransform),
                ] {
                    if i.key_pressed(key) {
                        return Some(action);
                    }
                }
            }
            None
        })
    }
}

impl eframe::App for Editor {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(feature = "capture")]
        if let Some(file) = std::env::var_os("R3F_CAPTURE") {
            use eframe::icon_data::IconDataExt;
            ctx.request_repaint();
            if ctx.cumulative_pass_nr() == 0 {
                if std::env::var_os("R3F_CAPTURE_EDIT").is_some() {
                    let initial = self.doc.clone();
                    assert!(initial.selected.is_some());
                    self.action(Action::Copy);
                    self.action(Action::Paste);
                    let pasted = self.doc.clone();
                    assert_eq!(pasted.scene.objects.len(), initial.scene.objects.len() + 1);
                    self.action(Action::Cut);
                    assert_eq!(self.doc.scene.objects, initial.scene.objects);
                    self.action(Action::RestoreHistory(-2));
                    assert!(self.doc == initial);
                    self.action(Action::RestoreHistory(1));
                    assert!(self.doc == pasted);
                    self.action(Action::Undo);
                    assert!(self.doc == initial);
                    self.redo.clear();
                }
                if std::env::var_os("R3F_CAPTURE_BLUEPRINT").is_some() {
                    self.capture_blueprint_graph();
                    self.action(Action::Play);
                    let logs = self.sim.as_mut().unwrap().take_blueprint_logs().collect::<Vec<_>>();
                    assert!(logs.iter().any(|message| message.contains("Low gravity enabled")));
                    self.action(Action::Stop);
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_SEQUENCER_CONTROLS").is_some() {
                    self.capture_sequencer_controls();
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_MODELING_ACCESS").is_some() {
                    self.capture_modeling_access();
                    self.saved = self.doc.scene.clone();
                }
                if let Ok(check) = std::env::var("R3F_CAPTURE_UI_ACCESS") {
                    self.capture_ui_access(&check);
                }
                if let Ok(shot) = std::env::var("R3F_CAPTURE_SOLID_FRACTURE") {
                    self.capture_solid_fracture(&shot);
                    self.redo.clear();
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_FRACTURE_MODE").is_some() {
                    let pattern = self.capture_fracture_workspace();
                    let source = self.doc.scene.objects[0].clone();
                    let expected = pattern.generate(&source).unwrap();
                    self.action(Action::ApplyFracture(pattern, None));
                    assert_eq!(self.doc.scene.objects, expected);
                    self.action(Action::Undo);
                    assert_eq!(self.doc.scene.objects, vec![source]);
                    self.redo.clear();
                    self.capture_fracture_workspace();
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_MATERIAL").is_some() {
                    self.capture_material_fixture();
                    self.saved = self.doc.scene.clone();
                }
                if let Ok(effect) = std::env::var("R3F_CAPTURE_POST_CATALOG") {
                    match effect.as_str() {
                        "panel" => self.workspace.capture_post_tab(),
                        "grayscale" => self.doc.scene.lighting.post.grayscale = 1.,
                        "sepia" => self.doc.scene.lighting.post.sepia = 0.85,
                        "gamma" => self.doc.scene.lighting.post.gamma = 1.65,
                        "brightness" => self.doc.scene.lighting.post.brightness = 0.17,
                        "hue" => self.doc.scene.lighting.post.hue_shift_deg = 70.,
                        "color_depth" => self.doc.scene.lighting.post.color_depth = 3,
                        "pixelation" => self.doc.scene.lighting.post.pixelation = 12.,
                        "scanlines" => self.doc.scene.lighting.post.scanlines = 0.70,
                        "dot_screen" => self.doc.scene.lighting.post.dot_screen = 0.65,
                        "tilt_shift" => self.doc.scene.lighting.post.tilt_shift = 0.9,
                        "depth_debug" => self.doc.scene.lighting.post.depth_debug = 1.,
                        "depth_outline" => self.doc.scene.lighting.post.depth_outline = 1.,
                        "bypass" => {
                            self.doc.scene.lighting.post.sepia = 1.;
                            self.doc.scene.lighting.post.pixelation = 18.;
                            self.doc.scene.lighting.post.gamma = 1.7;
                            self.workspace.show_post = false;
                        }
                        _ => {}
                    }
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_WORKSPACE_MENUS").is_some() {
                    let before = self.doc.scene.clone();
                    let original = self.landscape_mesh().expect("Basic Outdoor fixture");
                    self.action(Action::RunBuild(crate::ui::workspace_menus::BuildJob::Level));
                    let rebuilt = self.landscape_mesh().expect("Rebuilt landscape");
                    assert!(!Arc::ptr_eq(&original, &rebuilt));
                    assert_eq!(self.doc.scene, before);
                    self.capture_light_mixer();
                }
                if std::env::var_os("R3F_CAPTURE_POST_PANEL").is_some() {
                    self.workspace.capture_post_tab();
                }
                if std::env::var_os("R3F_CAPTURE_STATIC_MESH").is_some() {
                    self.capture_mesh_inspector();
                    self.saved = self.doc.scene.clone();
                }
                if let Ok(preset) = std::env::var("R3F_CAPTURE_WEATHER") {
                    use crate::weather::Preset;
                    let p = Preset::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(&preset)).expect("weather preset");
                    p.apply(&mut self.doc.scene.lighting);
                    if std::env::var_os("R3F_CAPTURE_WEATHER_MUTE").is_some() {
                        self.doc.scene.lighting.weather.precipitation = crate::weather::Precipitation::Off;
                        self.doc.scene.lighting.weather.tornado = 0.;
                    }
                    if let Ok(elevation) = std::env::var("R3F_CAPTURE_WEATHER_SUN") {
                        self.doc.scene.lighting.sun_elevation = elevation.parse().unwrap();
                        self.doc.scene.lighting.sun_azimuth = 25.;
                        self.doc.scene.lighting.sun_disk = true;
                    }
                    self.capture_weather_panel(std::env::var_os("R3F_CAPTURE_WEATHER_PANEL").is_some());
                    self.camera.focus = Vec3::new(0., 8., 0.);
                    self.camera.radius = 43.;
                    self.camera.pitch = 0.09;
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_ORBIT_PREFS").is_some() {
                    self.workspace.open_edit_preferences();
                }
                if let Ok(angle) = std::env::var("R3F_CAPTURE_SHADOW_ANGLE") {
                    self.doc.scene.lighting.sun_source_angle_deg =
                        angle.parse::<f32>().unwrap().clamp(0.1, 5.);
                    self.doc.scene.lighting.sun_disk = false;
                    self.saved = self.doc.scene.clone();
                }
                if let Ok(cover) = std::env::var("R3F_CAPTURE_CLOUD_COVER") {
                    self.doc.scene.lighting.cloud_cover = cover.parse::<f32>().unwrap().clamp(0., 1.);
                    self.camera.focus.y = std::env::var("R3F_CAPTURE_CLOUD_HEIGHT")
                        .ok().and_then(|v| v.parse().ok()).unwrap_or(40.);
                    self.camera.pitch = std::env::var("R3F_CAPTURE_CLOUD_PITCH")
                        .ok().and_then(|v| v.parse().ok()).unwrap_or(-0.45);
                    self.camera.radius = 32.;
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_MAP_SIZE").is_some() {
                    let land = self.doc.scene.landscape.as_mut().expect("outdoor terrain");
                    land.size_m = 24.;
                    land.depth_m = Some(16.);
                    land.cliff_depth_m = Some(3.);
                    self.action(Action::FrameLandscape);
                    self.select_workspace(2);
                    self.saved = self.doc.scene.clone();
                }
                if let Ok(value) = std::env::var("R3F_CAPTURE_LAND_SURFACE") {
                    let land = self.doc.scene.landscape.as_mut().unwrap();
                    land.hlod_distance = Some(match value.as_str() { "far" => 10., _ => 200. });
                    if value == "wide-checker" {
                        land.surface.checker_size_m = 0.50;
                    }
                    self.grid = value == "grid";
                    if value == "guides" {
                        self.select_workspace(2);
                        self.terrain_components = true;
                    }
                    self.camera.focus = Vec3::new(0., 1.3, 0.);
                    self.camera.radius = 23.;
                    self.camera.pitch = 0.15;
                    self.saved = self.doc.scene.clone();
                }
                if let Ok(profile) = std::env::var("R3F_CAPTURE_VOLUMES") {
                    use crate::volumes::Volume;
                    self.camera.focus = Vec3::new(0., 1.3, 0.);
                    self.camera.radius = 12.;
                    self.camera.pitch = 0.23;
                    if profile == "menu" || profile == "volumes" {
                        self.open_placement();
                        self.action(Action::AddVolume(Volume::Trigger));
                        assert!(matches!(self.doc.scene.objects.last().unwrap().volume, Some(Volume::Trigger)));
                    } else {
                        let settings=crate::stage::PostProcess { saturation: 0., ..Default::default() };
                        self.action(Action::AddVolume(Volume::PostProcess { settings }));
                        let i = self.doc.selected.unwrap();
                        let o = &mut self.doc.scene.objects[i];
                        o.position = if profile == "inside" { self.camera.eye().to_array() } else { [130.,20.,60.] };
                        self.doc.selected = None;
                        self.workspace.game_view = true;
                    }
                    self.saved = self.doc.scene.clone();
                }
                if std::env::var_os("R3F_CAPTURE_LAND_SCULPT").is_some() {
                    self.select_workspace(2);
                    self.brush = Brush::Raise;
                    self.camera.focus = Vec3::new(0., 1.3, 0.);
                    self.camera.radius = 23.;
                    self.camera.pitch = 0.15;
                }
                if std::env::var_os("R3F_CAPTURE_LAND_MANAGE").is_some() {
                    self.select_workspace(2);
                }
                if let Ok(ticks) = std::env::var("R3F_CAPTURE_SPHERE_FRACTURE") {
                    self.doc.scene.objects.truncate(2);
                    self.doc.selected = Some(0);
                    self.select_workspace(6);
                    self.action(Action::Fracture([2; 3]));
                    assert_eq!(
                        self.doc
                            .scene
                            .objects
                            .iter()
                            .filter(|o| o.shape.sphere_octant_sign().is_some())
                            .count(),
                        8
                    );
                    self.saved = self.doc.scene.clone();
                    if let Ok(ticks) = ticks.parse::<u32>() {
                        let mut sim = Simulation::new(&self.doc.scene);
                        for _ in 0..ticks.min(600) {
                            sim.tick();
                        }
                        sim.paused = true;
                        self.sim = Some(sim);
                    }
                }
            }

            if let Ok(setting) = std::env::var("R3F_CAPTURE_BLUR_TEST") {
                if let Ok(amount) = setting.parse::<f32>() {
                    self.doc.scene.lighting.post.motion_blur = amount.clamp(0., 1.);
                    self.saved.lighting.post.motion_blur = self.doc.scene.lighting.post.motion_blur;
                    let pass = ctx.cumulative_pass_nr();
                    if pass >= 3 && std::env::var_os("R3F_CAPTURE_STATIONARY").is_none() {
                        self.camera.yaw += 0.022;
                    }
                }
            }
            if ctx.cumulative_pass_nr() == 8 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                let icon = egui::IconData {
                    rgba: image.as_raw().to_vec(),
                    width: image.width() as u32,
                    height: image.height() as u32,
                };
                std::fs::write(file, icon.to_png_bytes().unwrap()).unwrap();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.confirm_discard() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if let Some(sim) = &mut self.sim {
            sim.advance(ctx.input(|i| i.stable_dt));
            for message in sim.take_blueprint_logs() {
                self.workspace.log(message);
            }
            if !sim.paused {
                ctx.request_repaint();
            }
        }
        if self.animation_playing && self.sim.is_none() {
            self.animation_frame += ctx.input(|i| i.stable_dt) * FPS;
            let end = self.animation_end() as f32;
            if self.animation_frame >= end {
                self.animation_frame = end;
                self.animation_playing = false;
            } else {
                ctx.request_repaint();
            }
        }
        let navigating_shot = ctx.input(|i| i.pointer.secondary_down());
        let mut action = if navigating_shot {
            None
        } else {
            self.shortcut(ctx)
        };
        if !ctx.wants_keyboard_input() && !navigating_shot && !self.workspace.edit.dialog_open() {
            self.workspace.shortcuts(ctx, &mut action);
        }
        let before = self.doc.clone();
        self.landscape_dabbed = false;
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.finish_landscape_stroke();
        }
        self.panels(ctx, &mut action);
        if self.doc.scene != before.scene && !self.landscape_dabbed {
            let time = ctx.input(|i| i.time);
            if time - self.last_edit > 0.55
                || before.selected != self.doc.selected
                || self.undo.is_empty()
            {
                self.remember(before);
            }
            self.last_edit = time;
        } else if self.doc.selected != before.selected || ctx.input(|i| i.pointer.any_released()) {
            self.last_edit = f64::NEG_INFINITY;
        }
        if let Some(action) = action {
            self.action(action);
            ctx.request_repaint();
        }
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(gl) = gl {
            unsafe {
                self.renderer.destroy(gl);
            }
        }
    }
}

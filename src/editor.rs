use crate::{
    camera::Camera,
    physics::Simulation,
    render::{Renderer, Shading},
    scene::{Object, Scene, Shape, LIMIT},
    viewport::AxisDrag,
};
use eframe::egui::{self, Context, Key};
use glam::Vec3;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::{path::PathBuf, sync::Arc};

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
    pub grid: bool,
    pub dragging: Option<AxisDrag>,
    pub snap: Option<f32>,
    pub shading: Shading,
    pub immersive: bool,
    pub path: Option<PathBuf>,
    saved: Scene,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    last_edit: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    New,
    Open,
    Sample,
    Save,
    SaveAs,
    Undo,
    Redo,
    Duplicate,
    Delete,
    Add(Shape),
    Play,
    Stop,
    Step,
    Focus,
    Home,
    Grid,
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
        let selected = (!scene.objects.is_empty()).then_some(0);
        Self {
            workspace: Default::default(),
            renderer: Arc::new(renderer),
            saved: scene.clone(),
            doc: Snapshot { scene, selected },
            camera: Camera::default(),
            sim: None,
            grid: true,
            dragging: None,
            snap: None,
            shading: Shading::Lit,
            immersive: false,
            path,
            undo: vec![],
            redo: vec![],
            last_edit: f64::NEG_INFINITY,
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

    fn confirm_discard(&self) -> bool {
        !self.dirty()
            || MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description("Discard unsaved changes to this scene?")
                .set_buttons(MessageButtons::YesNo)
                .show()
                == MessageDialogResult::Yes
    }

    fn load(&mut self, scene: Scene, path: Option<PathBuf>) {
        self.workspace.reset_scene();
        let selected = (!scene.objects.is_empty()).then_some(0);
        self.saved = scene.clone();
        self.doc = Snapshot { scene, selected };
        self.path = path;
        self.camera = Camera::default();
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

    fn action(&mut self, action: Action) {
        use Action::*;
        self.last_edit = f64::NEG_INFINITY;
        self.dragging = None;
        self.workspace.log(format!("{action:?}"));
        match action {
            Play => {
                if let Some(sim) = &mut self.sim {
                    sim.paused = !sim.paused;
                } else if let Err(e) = self.doc.scene.validate() {
                    error(e);
                } else {
                    self.sim = Some(Simulation::new(&self.doc.scene));
                }
            }
            Stop => self.sim = None,
            Step => {
                if let Some(sim) = &mut self.sim {
                    sim.paused = true;
                    sim.tick();
                }
            }
            Home => self.camera = Camera::default(),
            Grid => self.grid = !self.grid,
            Immersive => self.immersive = !self.immersive,
            Shade(mode) => self.shading = mode,
            Focus => {
                if let Some(i) = self.doc.selected {
                    let obj = &self.doc.scene.objects[i];
                    self.camera.focus = if let Some(sim) = &self.sim {
                        sim.model(i, obj.size).w_axis.truncate()
                    } else {
                        obj.position.into()
                    };
                    self.camera.radius = (Vec3::from(obj.size).length() * 2.1).clamp(2., 380.);
                }
            }
            _ if self.sim.is_some() => {}
            Save | SaveAs => self.save(matches!(action, SaveAs)),
            Sample => {
                if self.confirm_discard() {
                    self.load(Scene::example(), None);
                }
            }
            Open => {
                if let Some(path) = FileDialog::new()
                    .add_filter("R3F scene", &["json"])
                    .pick_file()
                {
                    match Scene::load(&path) {
                        Ok(scene) => {
                            if self.confirm_discard() {
                                self.load(scene, Some(path));
                            }
                        }
                        Err(e) => error(e),
                    }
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
                        },
                        None,
                    );
                }
            }
            Undo => {
                self.workspace.hidden.clear();
                if let Some(prev) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.doc, prev));
                }
            }
            Redo => {
                self.workspace.hidden.clear();
                if let Some(next) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.doc, next));
                }
            }
            Add(_) | Duplicate | Delete => {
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
                    Duplicate => {
                        if let Some(i) = self.doc.selected {
                            let mut copy = objects[i].clone();
                            copy.name =
                                format!("{} copy", copy.name.chars().take(59).collect::<String>());
                            copy.position[0] = (copy.position[0] + copy.size[0] + 0.2).min(1000.);
                            objects.push(copy);
                            self.doc.selected = Some(objects.len() - 1);
                        }
                    }
                    Delete => {
                        if let Some(i) = self.doc.selected {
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
            if i.key_pressed(Key::F11) {
                return Some(Immersive);
            }
            if i.modifiers.alt {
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
            if i.modifiers.command {
                for (key, action) in [
                    (Key::N, New),
                    (Key::O, Open),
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
                    (Key::Delete, Delete),
                    (Key::F, Focus),
                    (Key::Home, Home),
                    (Key::G, Grid),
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
            if !sim.paused {
                ctx.request_repaint();
            }
        }
        let mut action = self.shortcut(ctx);
        if !ctx.wants_keyboard_input() {
            self.workspace.shortcuts(ctx, &mut action);
        }
        let before = self.doc.clone();
        self.panels(ctx, &mut action);
        if self.doc.scene != before.scene {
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

use super::*;
use crate::camera::Projection;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuildJob {
    Validate,
    Geometry,
    Foliage,
    Level,
    LightingInfo,
}

impl BuildJob {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Validate => "Validate Current Level",
            Self::Geometry => "Rebuild Landscape Geometry",
            Self::Foliage => "Rebuild Foliage Proxies",
            Self::Level => "Build Current Level",
            Self::LightingInfo => "Lighting Info",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowTarget {
    Sequencer,
    Content,
    Details,
    Material,
    Mesh,
    Outliner,
    Layers,
    World,
    Post,
    LightMixer,
    Weather,
    Placement,
    Log,
    Diagnostics,
    Shortcuts,
    Toolbar,
    Game,
    Immersive,
    View(Projection),
}

impl WindowTarget {
    fn title(self) -> &'static str {
        match self {
            Self::Sequencer => "Sequencer",
            Self::Content => "Content Drawer",
            Self::Details => "Details",
            Self::Material => "Material Graph",
            Self::Mesh => "Static Mesh Editor",
            Self::Outliner => "Outliner",
            Self::Layers => "Layers",
            Self::World => "World Settings",
            Self::Post => "Post Processing / Color Grading",
            Self::LightMixer => "Environment Light Mixer",
            Self::Weather => "Weather",
            Self::Placement => "Place Actors",
            Self::Log => "Output Log",
            Self::Diagnostics => "Diagnostics",
            Self::Shortcuts => "Keyboard Shortcuts",
            Self::Toolbar => "Show Viewport Toolbar",
            Self::Game => "Game View",
            Self::Immersive => "Immersive View",
            Self::View(projection) => projection.label(),
        }
    }
}

const WINDOW_GROUPS: [(&str, &[WindowTarget]); 5] = [
    ("Cinematics", &[WindowTarget::Sequencer]),
    (
        "Content & Details",
        &[
            WindowTarget::Content,
            WindowTarget::Details,
            WindowTarget::Material,
            WindowTarget::Mesh,
        ],
    ),
    (
        "Level Editor",
        &[
            WindowTarget::Outliner,
            WindowTarget::Layers,
            WindowTarget::World,
            WindowTarget::Post,
            WindowTarget::LightMixer,
            WindowTarget::Weather,
            WindowTarget::Placement,
        ],
    ),
    (
        "Viewports",
        &[
            WindowTarget::View(Projection::Perspective),
            WindowTarget::View(Projection::Top),
            WindowTarget::View(Projection::Bottom),
            WindowTarget::View(Projection::Front),
            WindowTarget::View(Projection::Back),
            WindowTarget::View(Projection::Left),
            WindowTarget::View(Projection::Right),
            WindowTarget::Toolbar,
            WindowTarget::Game,
            WindowTarget::Immersive,
        ],
    ),
    (
        "Logs & Help",
        &[
            WindowTarget::Log,
            WindowTarget::Diagnostics,
            WindowTarget::Shortcuts,
        ],
    ),
];

fn group_title(ui: &mut Ui, title: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title.to_uppercase()).size(10.).color(MUTED));
        ui.separator();
    });
}
fn menu_filter(ui: &mut Ui, id: &str) -> String {
    ui.set_min_width(310.);
    let id = ui.id().with(id);
    let mut value = ui.data_mut(|d| d.get_temp::<String>(id).unwrap_or_default());
    ui.add(
        TextEdit::singleline(&mut value)
            .hint_text("Search menu...")
            .desired_width(300.),
    );
    ui.data_mut(|d| d.insert_temp(id, value.clone()));
    value.trim().to_lowercase()
}

impl Editor {
    pub(super) fn window_menu(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        let filter = menu_filter(ui, "window-menu-filter");
        let mut count = 0;
        let edit = self.sim.is_none();
        let mesh = self
            .doc
            .selected
            .and_then(|i| self.doc.scene.objects.get(i))
            .is_some_and(|o| o.volume.is_none());
        for (group, targets) in WINDOW_GROUPS {
            let rows = targets
                .iter()
                .copied()
                .filter(|target| {
                    filter.is_empty()
                        || target.title().to_lowercase().contains(&filter)
                        || group.to_lowercase().contains(&filter)
                })
                .collect::<Vec<_>>();
            if rows.is_empty() {
                continue;
            }
            count += rows.len();
            if group == "Viewports" && filter.is_empty() {
                ui.menu_button("Viewports", |ui| {
                    for target in rows {
                        self.window_row(ui, q, target, edit, mesh);
                    }
                });
            } else {
                group_title(ui, group);
                for target in rows {
                    self.window_row(ui, q, target, edit, mesh);
                }
            }
        }
        if count == 0 {
            ui.weak("No matching panels or views.");
        }
    }

    fn window_row(
        &mut self,
        ui: &mut Ui,
        q: &mut Option<Action>,
        target: WindowTarget,
        edit: bool,
        mesh: bool,
    ) {
        use WindowTarget::*;
        let workspace = &self.workspace;
        let active = match target {
            Sequencer => self.timeline_open,
            Content => workspace.tray == Tray::Content,
            Details => {
                workspace.show_dock
                    && workspace.show_details
                    && !workspace.world
                    && !workspace.post_tab
            }
            Outliner => workspace.show_dock && workspace.show_tree && !workspace.layers,
            Layers => workspace.show_dock && workspace.show_tree && workspace.layers,
            World => workspace.show_dock && workspace.show_details && workspace.world,
            Post => workspace.show_dock && workspace.show_details && workspace.post_tab,
            Placement => workspace.placement,
            LightMixer => workspace.light_mixer,
            Weather => workspace.weather_open,
            Log => workspace.tray == Tray::Log,
            Diagnostics => workspace.tray == Tray::Diagnostics,
            Shortcuts => workspace.tray == Tray::Help,
            Toolbar => workspace.show_view_toolbar,
            Game => workspace.game_view,
            Immersive => self.immersive,
            View(projection) => self.camera.projection == projection,
            _ => false,
        };
        if matches!(target, Material | Mesh) {
            if !edit {
                ui.add_enabled(false, Button::new(target.title()).frame(false))
                    .on_disabled_hover_text("Stop physics playback before editing a mesh or material.");
                return;
            }
            if !mesh {
                ui.menu_button(target.title(), |ui| {
                    ui.label("Choose a mesh actor to open this editor.");
                    let query = menu_filter(ui, if target == Material { "material-actors" } else { "mesh-actors" });
                    let mut count = 0;
                    ScrollArea::vertical().max_height(250.).show(ui, |ui| {
                        for (index, actor) in self.doc.scene.objects.iter().enumerate()
                            .filter(|(_, o)| o.volume.is_none())
                            .filter(|(_, o)| o.name.to_lowercase().contains(&query))
                        {
                            count += 1;
                            item(ui, q, &actor.name, Action::InspectActor {
                                index, material: target == Material,
                            }, true);
                        }
                    });
                    if count == 0 {
                        if self.doc.scene.objects.iter().all(|o| o.volume.is_some()) {
                            ui.weak("No mesh actors in this level.");
                            if ui.button("Open Place Actors").clicked() {
                                self.workspace.placement = true;
                                ui.close_menu();
                            }
                        } else {
                            ui.weak("No matching actors.");
                        }
                    }
                });
                return;
            }
        }
        if !ui.add(Button::new(target.title()).selected(active).frame(false)).clicked()
        {
            return;
        }
        match target {
            Sequencer => self.timeline_open = !self.timeline_open,
            Content => self.workspace.toggle(Tray::Content),
            Details => {
                self.workspace.show_dock = true;
                self.workspace.show_details = true;
                self.workspace.world = false;
                self.workspace.post_tab = false;
            }
            Outliner | Layers => {
                self.workspace.show_dock = true;
                self.workspace.show_tree = true;
                self.workspace.layers = target == Layers;
            }
            World | Post => {
                self.workspace.show_dock = true;
                self.workspace.show_details = true;
                self.workspace.world = target == World;
                self.workspace.post_tab = target == Post;
            }
            LightMixer => self.workspace.light_mixer = !self.workspace.light_mixer,
            Weather => self.workspace.weather_open = !self.workspace.weather_open,
            Placement => self.workspace.placement = !self.workspace.placement,
            Log => self.workspace.toggle(Tray::Log),
            Diagnostics => self.workspace.toggle(Tray::Diagnostics),
            Shortcuts => self.workspace.toggle(Tray::Help),
            Toolbar => *q = Some(Action::ViewToolbar),
            Game => *q = Some(Action::GameView),
            Immersive => *q = Some(Action::Immersive),
            View(projection) => *q = Some(Action::Projection(projection)),
            Material => *q = Some(Action::OpenMaterial),
            Mesh => *q = Some(Action::OpenMeshInspector),
        }
        ui.close_menu();
    }

    pub(super) fn build_menu(&self, ui: &mut Ui, q: &mut Option<Action>) {
        let filter = menu_filter(ui, "build-menu-filter");
        let mut count = 0;
        for (title, jobs) in [
            ("Level", &[BuildJob::Level, BuildJob::Validate][..]),
            ("Lighting", &[BuildJob::LightingInfo][..]),
            ("Geometry", &[BuildJob::Geometry, BuildJob::Foliage][..]),
        ] {
            let matches = jobs
                .iter()
                .copied()
                .filter(|job| {
                    title.to_lowercase().contains(&filter)
                        || job.label().to_lowercase().contains(&filter)
                })
                .collect::<Vec<_>>();
            if matches.is_empty() {
                continue;
            }
            count += matches.len();
            group_title(ui, title);
            for job in matches {
                let enable = match job {
                    BuildJob::Geometry => self.sim.is_none() && self.doc.scene.landscape.is_some(),
                    BuildJob::Foliage => {
                        self.sim.is_none()
                            && self
                                .doc
                                .scene
                                .landscape
                                .as_ref()
                                .is_some_and(|l| l.hlod_distance.is_some() && !l.trees.is_empty())
                    }
                    BuildJob::Level => self.sim.is_none(),
                    _ => true,
                };
                let reason = if self.sim.is_some() {
                    "Stop physics playback to rebuild editable level data."
                } else if self.doc.scene.landscape.is_none() {
                    "Create a landscape first in Landscape Mode."
                } else {
                    "Enable the landscape's foliage proxies and paint some foliage first."
                };
                item_with_hint(ui, q, job.label(), Action::RunBuild(job), enable, reason);
            }
        }
        if count == 0 {
            ui.weak("No matching build actions.");
        }
    }

    pub(crate) fn build_report(&mut self, job: BuildJob) {
        self.workspace.tray = Tray::Log;
        if let Err(reason) = self.doc.scene.validate() {
            self.workspace
                .log(format!("{} failed: {reason}", job.label()));
            return;
        }
        match job {
            BuildJob::Validate => self.workspace.log(
                "Level validation passed (actors, terrain, timeline, materials and Blueprints)."
                    .into(),
            ),
            BuildJob::LightingInfo => {
                let l = self.doc.scene.lighting;
                self.workspace.log(format!(
                    "Real-time sun: {:.2} strength at {:.1} degrees elevation. Sky fill: {:.2}.",
                    l.sun_strength, l.sun_elevation, l.sky_brightness
                ));
                self.workspace.log(format!(
                    "Cloud cover {:.2}; haze {:.4}; exposure {:+.2} EV. No baked lighting build.",
                    l.cloud_cover, l.fog_density, l.exposure_ev
                ));
            }
            _ => {
                let Some(mesh) = self.rebuild_landscape_mesh() else {
                    self.workspace.log(format!(
                        "{}: level valid. No landscape needs rebuilding.",
                        job.label()
                    ));
                    return;
                };
                let chunks = mesh.chunks.len();
                let triangles = mesh.sections[0].0.len() / 3
                    + mesh
                        .chunks
                        .iter()
                        .map(|c| c.near[0].0.len() / 3)
                        .sum::<usize>();
                let foliage_near = mesh
                    .chunks
                    .iter()
                    .map(|c| (c.near[1].0.len() + c.near[2].0.len()) / 3)
                    .sum::<usize>();
                let foliage_far = mesh
                    .chunks
                    .iter()
                    .map(|c| (c.far[1].0.len() + c.far[2].0.len()) / 3)
                    .sum::<usize>();
                self.workspace.log(format!(
                    "{}: {triangles} terrain triangles across {} draw partitions.",
                    job.label(),
                    chunks.max(1)
                ));
                if chunks > 0 && foliage_near > 0 {
                    self.workspace.log(format!("Foliage geometry: {foliage_near} near triangles, {foliage_far} proxy triangles."));
                }
                self.workspace.log(
                    "Native landscape render data rebuilt; authored scene is unchanged.".into(),
                );
            }
        }
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_light_mixer(&mut self) {
        self.workspace.light_mixer = true;
    }

    pub(super) fn mixer_window(&mut self, ctx: &Context) {
        if !self.workspace.light_mixer {
            return;
        }
        let mut open = true;
        Window::new("Environment Light Mixer")
            .id(Id::new("native_light_mixer"))
            .open(&mut open)
            .default_width(360.)
            .show(ctx, |ui| {
                let light = &mut self.doc.scene.lighting;
                ui.weak("Edits the current level's native sun, sky, clouds and haze.");
                ui.add_enabled_ui(self.sim.is_none(), |ui| {
                    Grid::new("native_light_mixer_settings")
                        .spacing(vec2(12., 8.))
                        .show(ui, |ui| {
                            for (name, v, lo, hi, speed) in [
                                ("Sun Intensity", &mut light.sun_strength, 0., 8., 0.025),
                                ("Sun Azimuth", &mut light.sun_azimuth, -180., 180., 1.),
                                ("Sun Elevation", &mut light.sun_elevation, -90., 90., 0.5),
                                (
                                    "Sun Temperature (K)",
                                    &mut light.sun_temperature_k,
                                    1700.,
                                    12000.,
                                    20.,
                                ),
                                (
                                    "Sun Source Angle",
                                    &mut light.sun_source_angle_deg,
                                    0.1,
                                    5.,
                                    0.025,
                                ),
                                ("Sky Brightness", &mut light.sky_brightness, 0., 4., 0.02),
                                ("Cloud Cover", &mut light.cloud_cover, 0., 1., 0.01),
                                ("Cloud Base (m)", &mut light.cloud_base_m, 45., 650., 1.),
                                ("Height Haze", &mut light.fog_density, 0., 0.08, 0.0005),
                            ] {
                                ui.label(name);
                                ui.add(DragValue::new(v).range(lo..=hi).speed(speed));
                                ui.end_row();
                            }
                        });
                    ui.checkbox(&mut light.sun_disk, "Show Sun Disk");
                    ui.checkbox(&mut light.use_sun_temperature, "Use Sun Temperature");
                });
                if ui.button("Open World Settings").clicked() {
                    self.workspace.show_dock = true;
                    self.workspace.show_details = true;
                    self.workspace.world = true;
                    self.workspace.post_tab = false;
                }
            });
        self.workspace.light_mixer = open;
    }
}

use super::*;
use crate::{
    camera::{Camera, Projection, SavedCamera},
    camera_track::{valid_camera_keys, CameraKey},
    stage::{KeyEasing, PostProcess, MAX_FRAME},
    volumes::Volume,
};
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Motion {
    Rail,
    Crane,
    Shake,
}

impl Motion {
    fn label(self) -> &'static str {
        match self {
            Self::Rail => "Camera Rail Move",
            Self::Crane => "Camera Crane Move",
            Self::Shake => "Camera Shake",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CameraMove {
    motion: Motion,
    start: u32,
    duration: u32,
    strength: f32,
}

impl CameraMove {
    fn new(motion: Motion, start: u32) -> Self {
        Self {
            motion,
            start,
            duration: if motion == Motion::Shake { 24 } else { 48 },
            strength: match motion {
                Motion::Rail => 3.,
                Motion::Crane => 2.,
                Motion::Shake => 1.4,
            },
        }
    }

    fn bake(self, base: SavedCamera, track: &[CameraKey]) -> Result<Vec<CameraKey>, &'static str> {
        let end = self
            .start
            .checked_add(self.duration)
            .filter(|&f| f <= MAX_FRAME)
            .ok_or("The move extends beyond the last supported frame.")?;
        if self.duration < 8 || !self.strength.is_finite() || self.strength == 0. {
            return Err("Use at least eight frames and a nonzero amount.");
        }
        if track.iter().any(|k| (self.start..=end).contains(&k.frame)) {
            return Err("This range already contains camera keys. Choose an empty range.");
        }
        let amount = self.strength;
        let key = |frame, camera, easing| CameraKey {
            frame,
            camera,
            easing,
        };
        let mut keys = Vec::with_capacity(9);
        let mut target = base;
        match self.motion {
            Motion::Rail | Motion::Crane => {
                let shift = if self.motion == Motion::Rail {
                    let camera = Camera::from(base);
                    (camera.focus - camera.eye())
                        .normalize()
                        .cross(Vec3::Y)
                        .normalize_or_zero()
                        * amount
                } else {
                    Vec3::Y * amount
                };
                if shift == Vec3::ZERO {
                    return Err("Choose a camera angle with a horizontal direction.");
                }
                target.focus = (Vec3::from(base.focus) + shift).to_array();
                keys.push(key(self.start, base, KeyEasing::EaseInOut));
                keys.push(key(end, target, KeyEasing::Linear));
            }
            Motion::Shake => {
                // Authored keyframes, not wall-clock noise. Endpoints restore the exact pose.
                use std::f32::consts::{PI, TAU};
                for i in 0..=8 {
                    let envelope = (PI * i as f32 / 8.).sin();
                    let mut pose = base;
                    if i != 0 && i != 8 {
                        let a = amount.to_radians() * envelope;
                        pose.yaw =
                            (base.yaw + a * (i as f32 * 2.13).sin() + PI).rem_euclid(TAU) - PI;
                        pose.pitch =
                            (base.pitch + a * 0.45 * (i as f32 * 1.72).cos()).clamp(-1.55, 1.55);
                    }
                    keys.push(key(
                        self.start + i * self.duration / 8,
                        pose,
                        KeyEasing::EaseInOut,
                    ));
                }
            }
        }
        if !valid_camera_keys(&keys) {
            return Err("The requested move would create an invalid camera pose.");
        }
        let mut result = track.to_vec();
        let offset = result.partition_point(|k| k.frame < self.start);
        result.splice(offset..offset, keys);
        Ok(result)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ToolPage {
    Environment,
    Post,
    Modeling,
    Fracture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    Cube,
    Sphere,
    Landscape,
    Rig,
    Camera,
    Rail,
    Crane,
    Shake,
    Sequence,
    Lighting,
    Effects,
    Modeling,
    Fracture,
    BlockingVolume,
    CameraBlockingVolume,
    PhysicsVolume,
    TriggerVolume,
    KillZVolume,
    PostProcessVolume,
    CullDistanceVolume,
}
impl Entry {
    fn name(self) -> &'static str {
        match self {
            Self::Cube => "Cube",
            Self::Sphere => "Sphere",
            Self::Landscape => "Landscape",
            Self::Rig => "Practice Character Rig",
            Self::Camera => "Shot Camera from View",
            Self::Rail => Motion::Rail.label(),
            Self::Crane => Motion::Crane.label(),
            Self::Shake => Motion::Shake.label(),
            Self::Sequence => "Level Sequence (Sequencer)",
            Self::Lighting => "Edit Sun, Sky and Haze",
            Self::Effects => "Open Post Processing",
            Self::Modeling => "Open Modeling Mode",
            Self::Fracture => "Open Fracture Mode",
            Self::BlockingVolume => "Blocking Volume",
            Self::CameraBlockingVolume => "Camera Blocking Volume",
            Self::PhysicsVolume => "Physics Volume",
            Self::TriggerVolume => "Trigger Volume",
            Self::KillZVolume => "Kill Z Volume",
            Self::PostProcessVolume => "Post Process Volume",
            Self::CullDistanceVolume => "Cull Distance Volume",
        }
    }

    fn command(self) -> Action {
        match self {
            Self::Cube => Action::Add(Primitive::Box),
            Self::Sphere => Action::Add(Primitive::Sphere),
            Self::Landscape => Action::CreateLandscape,
            Self::Rig => Action::AddPracticeRig,
            Self::Camera => Action::StorePlacementCamera,
            Self::Sequence => Action::OpenLevelSequence,
            Self::Lighting => Action::OpenPlacementTool(ToolPage::Environment),
            Self::Effects => Action::OpenPlacementTool(ToolPage::Post),
            Self::Modeling => Action::OpenPlacementTool(ToolPage::Modeling),
            Self::Fracture => Action::OpenPlacementTool(ToolPage::Fracture),
            Self::BlockingVolume => Action::AddVolume(Volume::Blocking),
            Self::CameraBlockingVolume => Action::AddVolume(Volume::CameraBlocking),
            Self::PhysicsVolume => Action::AddVolume(Volume::Physics { gravity_y: -2.5 }),
            Self::TriggerVolume => Action::AddVolume(Volume::Trigger),
            Self::KillZVolume => Action::AddVolume(Volume::KillZ),
            Self::PostProcessVolume => Action::AddVolume(Volume::PostProcess {
                settings: PostProcess {
                    saturation: 0.65,
                    ..Default::default()
                },
            }),
            Self::CullDistanceVolume => Action::AddVolume(Volume::CullDistance { distance_m: 30. }),
            Self::Rail => Action::OpenCameraMove(Motion::Rail),
            Self::Crane => Action::OpenCameraMove(Motion::Crane),
            Self::Shake => Action::OpenCameraMove(Motion::Shake),
        }
    }

    fn enabled(self, editor: &Editor) -> bool {
        editor.sim.is_none()
            && match self {
                Self::Cube
                | Self::Sphere
                | Self::BlockingVolume
                | Self::CameraBlockingVolume
                | Self::PhysicsVolume
                | Self::TriggerVolume
                | Self::KillZVolume
                | Self::PostProcessVolume
                | Self::CullDistanceVolume => editor.doc.scene.objects.len() < LIMIT,
                Self::Landscape => editor.doc.scene.landscape.is_none(),
                Self::Rig => editor.doc.scene.rig.is_none(),
                Self::Camera | Self::Rail | Self::Crane | Self::Shake => {
                    editor.camera.projection == Projection::Perspective
                }
                _ => true,
            }
    }
}

const GROUPS: [(&str, &[Entry]); 7] = [
    ("Basic", &[Entry::Landscape, Entry::Rig]),
    ("Lights", &[Entry::Lighting]),
    ("Shapes", &[Entry::Cube, Entry::Sphere]),
    (
        "Cinematic",
        &[
            Entry::Camera,
            Entry::Rail,
            Entry::Crane,
            Entry::Shake,
            Entry::Sequence,
        ],
    ),
    ("Visual Effects", &[Entry::Effects]),
    ("Geometry", &[Entry::Modeling, Entry::Fracture]),
    (
        "Volumes",
        &[
            Entry::BlockingVolume,
            Entry::CameraBlockingVolume,
            Entry::PhysicsVolume,
            Entry::TriggerVolume,
            Entry::KillZVolume,
            Entry::PostProcessVolume,
            Entry::CullDistanceVolume,
        ],
    ),
];

fn place_entry(
    ui: &mut Ui,
    editor: &Editor,
    q: &mut Option<Action>,
    entry: Entry,
    recent: &mut Vec<Entry>,
    popup: bool,
) {
    if ui
        .add_enabled(
            entry.enabled(editor),
            Button::new(entry.name())
                .min_size(vec2(180., 24.))
                .frame(false),
        )
        .clicked()
    {
        *q = Some(entry.command());
        recent.retain(|&before| before != entry);
        recent.insert(0, entry);
        recent.truncate(5);
        if popup {
            ui.close_menu();
            ui.memory_mut(|m| m.close_popup());
        }
    }
}

impl Editor {
    pub(super) fn placement_menu(&self, ui: &mut Ui, q: &mut Option<Action>, popup: bool) {
        let id = Id::new("native-placement");
        let filter_id = ui.id().with("placement-filter");
        let mut filter = ui.data_mut(|data| data.get_temp::<String>(filter_id).unwrap_or_default());
        let mut recent = ui.data_mut(|data| data.get_temp::<Vec<Entry>>(id).unwrap_or_default());
        ui.set_min_width(218.);
        ui.add(
            TextEdit::singleline(&mut filter)
                .desired_width(206.)
                .hint_text("Search placeable items"),
        );
        let query = filter.trim().to_lowercase();
        if popup && query.is_empty() {
            ui.label(RichText::new("GET CONTENT").size(10.).color(MUTED));
            item(
                ui,
                q,
                "Import Actors from R3F Level...",
                Action::ImportNativeContent,
                self.sim.is_none(),
            );
            item(
                ui,
                q,
                "Open Content Drawer",
                Action::OpenContentDrawer,
                true,
            );
            item(ui, q, "Open R3F Level...", Action::Open, self.sim.is_none());
            item(
                ui,
                q,
                "Place Actors Panel",
                Action::OpenPlacementPanel,
                true,
            );
            ui.separator();
        }
        ui.label(RichText::new("PLACE ACTORS").size(10.).color(MUTED));
        let mut count = 0;
        for (group, entries) in GROUPS {
            let matches = entries
                .iter()
                .copied()
                .filter(|e| {
                    e.name().to_lowercase().contains(&query)
                        || group.to_lowercase().contains(&query)
                })
                .collect::<Vec<_>>();
            if matches.is_empty() {
                continue;
            }
            count += matches.len();
            if popup && query.is_empty() {
                ui.menu_button(group, |ui| {
                    for entry in matches {
                        place_entry(ui, self, q, entry, &mut recent, popup);
                    }
                });
            } else {
                ui.strong(group);
                for entry in matches {
                    place_entry(ui, self, q, entry, &mut recent, popup);
                }
            }
        }
        if popup && query.is_empty() {
            ui.menu_button("All", |ui| {
                ScrollArea::vertical().max_height(440.).show(ui, |ui| {
                    for (_, entries) in GROUPS {
                        for &entry in entries {
                            place_entry(ui, self, q, entry, &mut recent, popup);
                        }
                    }
                });
            });
        }
        if count == 0 {
            ui.weak("No matching items.");
        }
        if query.is_empty() && !recent.is_empty() {
            ui.separator();
            ui.label(RichText::new("RECENT").size(10.).color(MUTED));
            for entry in recent.clone() {
                place_entry(ui, self, q, entry, &mut recent, popup);
            }
        }
        ui.data_mut(|data| {
            data.insert_temp(filter_id, filter);
            data.insert_temp(id, recent);
        });
    }

    pub(crate) fn open_placement_tool(&mut self, page: ToolPage) {
        match page {
            ToolPage::Environment | ToolPage::Post => {
                self.workspace.show_dock = true;
                self.workspace.show_details = true;
                self.workspace.post_tab = matches!(page, ToolPage::Post);
                self.workspace.world = !self.workspace.post_tab;
            }
            ToolPage::Modeling => self.select_workspace(5),
            ToolPage::Fracture => self.select_workspace(6),
        }
    }

    pub(crate) fn open_placement(&mut self) {
        self.workspace.placement = true;
    }
    pub(crate) fn content_from_placement(&mut self) {
        self.workspace.tray = Tray::Content;
    }
    pub(crate) fn queue_camera_motion(&mut self, motion: Motion) {
        self.workspace.camera_move = Some(CameraMove::new(
            motion,
            self.animation_frame.max(0.).round() as u32,
        ));
    }

    pub(crate) fn place_on_timeline(&mut self, motion: CameraMove) {
        if self.camera.projection != Projection::Perspective {
            return;
        }
        let base = self
            .doc
            .scene
            .camera_at(motion.start as f32)
            .unwrap_or_else(|| self.camera.saved());
        match motion.bake(base, &self.doc.scene.camera_keys) {
            Ok(keys) => {
                let before = self.doc.clone();
                self.doc.scene.camera_keys = keys;
                if self.doc.scene.shot_camera.is_none() {
                    self.doc.scene.shot_camera = Some(base);
                }
                self.open_animation_workspace();
                self.dope.span = self.dope.span.max(self.animation_end());
                self.dope.preview_shot = true;
                self.animation_frame = motion.start as f32;
                self.animation_preview = true;
                self.animation_playing = false;
                self.remember_sheet_edit(before);
                self.workspace.camera_move = None;
            }
            Err(message) => self.workspace.log(message.into()),
        }
    }

    pub(super) fn placement_windows(&mut self, ctx: &Context, q: &mut Option<Action>) {
        #[cfg(feature = "capture")]
        if ctx.cumulative_pass_nr() == 0 && std::env::var_os("R3F_CAPTURE_PLACEMENT").is_some() {
            self.open_placement();
        }
        if self.workspace.placement {
            let mut open = true;
            Window::new("Place Actors")
                .id(Id::new("native-place-actors"))
                .open(&mut open)
                .default_width(238.)
                .show(ctx, |ui| {
                    ScrollArea::vertical()
                        .max_height(505.)
                        .show(ui, |ui| self.placement_menu(ui, q, false));
                });
            self.workspace.placement = open;
        }
        let Some(mut motion) = self.workspace.camera_move else {
            return;
        };
        let mut open = true;
        Window::new(motion.motion.label())
            .id(Id::new("native-camera-move"))
            .open(&mut open)
            .default_width(324.)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("Bake editable keys into the Shot Camera track.");
                Grid::new("motion-params")
                    .spacing(vec2(16., 8.))
                    .show(ui, |ui| {
                        ui.label("Start frame");
                        ui.add(DragValue::new(&mut motion.start).range(0..=MAX_FRAME));
                        ui.end_row();
                        ui.label("Duration");
                        ui.add(
                            DragValue::new(&mut motion.duration)
                                .range(8..=600)
                                .suffix(" frames"),
                        );
                        ui.end_row();
                        ui.label(match motion.motion {
                            Motion::Rail => "Track sideways",
                            Motion::Crane => "Rise/fall",
                            Motion::Shake => "Angle",
                        });
                        let (range, suffix) = if motion.motion == Motion::Shake {
                            (0.1..=15., "°")
                        } else {
                            (-100.0..=100., " m")
                        };
                        ui.add(
                            DragValue::new(&mut motion.strength)
                                .range(range)
                                .speed(0.1)
                                .suffix(suffix),
                        );
                        ui.end_row();
                    });
                let base = self
                    .doc
                    .scene
                    .camera_at(motion.start as f32)
                    .unwrap_or_else(|| self.camera.saved());
                let preview = motion.bake(base, &self.doc.scene.camera_keys);
                if let Err(message) = &preview {
                    ui.weak(*message);
                }
                if ui
                    .add_enabled(
                        preview.is_ok()
                            && self.sim.is_none()
                            && self.camera.projection == Projection::Perspective,
                        Button::new("Add camera keys"),
                    )
                    .clicked()
                {
                    *q = Some(Action::BakeCameraMove(motion));
                }
            });
        self.workspace.camera_move = open.then_some(motion);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_moves_are_deterministic_and_preserve_disjoint_keys() {
        let camera = Camera::default().saved();
        let existing = [CameraKey {
            frame: 10,
            camera,
            easing: KeyEasing::Linear,
        }];
        for kind in [Motion::Rail, Motion::Crane, Motion::Shake] {
            let request = CameraMove::new(kind, 12);
            let baked = request.bake(camera, &existing).unwrap();
            assert_eq!(baked, request.bake(camera, &existing).unwrap());
            assert_eq!(baked[0], existing[0]);
            assert_eq!(baked[1].camera, camera);
            match kind {
                Motion::Rail => {
                    let shift =
                        Vec3::from(baked.last().unwrap().camera.focus) - Vec3::from(camera.focus);
                    assert!((shift.length() - 3.).abs() < 1e-5 && shift.y.abs() < 1e-5);
                }
                Motion::Crane => assert!(
                    (baked.last().unwrap().camera.focus[1] - camera.focus[1] - 2.).abs() < 1e-6
                ),
                Motion::Shake => {
                    assert_eq!(baked.last().unwrap().camera, camera);
                    assert_ne!(baked[2].camera, camera);
                }
            }
        }
        assert!(CameraMove::new(Motion::Rail, 10)
            .bake(camera, &existing)
            .is_err());
        assert!(CameraMove::new(Motion::Crane, MAX_FRAME - 1)
            .bake(camera, &[])
            .is_err());
    }
}

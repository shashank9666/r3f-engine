use super::*;
use crate::{
    camera_track::CameraKey,
    dope::{self, Drag, Key as DKey, KeyRef, Track},
    rig::RotationKey,
    stage::{KeyEasing, TransformKey, MAX_FRAME},
};
use glam::{EulerRot, Quat};

const LABEL: f32 = 158.;
const ROW: f32 = 20.;

fn frame_at(rect: Rect, x: f32, start: u32, span: u32) -> u32 {
    (start as f32 + ((x - rect.left()) / rect.width()).clamp(0., 1.) * span as f32)
        .round()
        .clamp(0., MAX_FRAME as f32) as u32
}
fn frame_x(rect: Rect, frame: u32, start: u32, span: u32) -> f32 {
    rect.left() + (frame as f32 - start as f32) * rect.width() / span as f32
}
fn axis_values(
    ui: &mut Ui,
    label: &str,
    value: &mut [f32; 3],
    range: std::ops::RangeInclusive<f32>,
) {
    ui.label(label);
    for (axis, v) in ["X ", "Y ", "Z "].into_iter().zip(value) {
        ui.add(
            DragValue::new(v)
                .prefix(axis)
                .range(range.clone())
                .speed(0.25)
                .max_decimals(3),
        );
    }
}
fn angles(rot: Quat) -> [f32; 3] {
    let (x, y, z) = rot.to_euler(EulerRot::XYZ);
    [x.to_degrees(), y.to_degrees(), z.to_degrees()]
}

impl Editor {
    fn sheet_track_label(&self, track: Track) -> Option<String> {
        match track {
            Track::Camera => Some("Shot Camera".into()),
            Track::Object(i) => self.doc.scene.objects.get(i)
                .filter(|object| object.volume.is_none())
                .map(|object| object.name.clone()),
            Track::Joint(i) => self.doc.scene.rig.as_ref()?.joints.get(i)
                .map(|joint| format!("Rig > {}", joint.name)),
        }
    }

    fn apply_key(&mut self, at: KeyRef, key: DKey) {
        let mut result = self.doc.scene.clone();
        if dope::put(&mut result, at, key) {
            match result.validate() {
                Ok(()) => {
                    self.doc.scene = result;
                    self.dope.status.clear();
                }
                Err(err) => self.dope.status = err,
            }
        }
    }

    fn choose_track(&mut self, track: Track) {
        self.dope.active = Some(track);
        if let Track::Object(index) = track {
            self.doc.selected = Some(index);
        }
    }

    fn choose_key(&mut self, at: KeyRef, extend: bool) {
        self.choose_track(at.track);
        if !extend {
            self.dope.selection.clear();
        }
        if !self.dope.selection.insert(at) && extend {
            self.dope.selection.remove(&at);
        }
        self.animation_playing = false;
        self.animation_preview = true;
        self.animation_frame = at.frame as f32;
    }

    fn retime_selection(&mut self, delta: i32) {
        if delta == 0 {
            return;
        }
        match dope::retime(&mut self.doc.scene, &self.dope.selection, delta) {
            Ok(selection) => {
                self.fresh_key_edit();
                self.dope.selection = selection;
                self.animation_frame =
                    (self.animation_frame + delta as f32).clamp(0., MAX_FRAME as f32);
                self.dope.status.clear();
            }
            Err(err) => self.dope.status = err.into(),
        }
    }

    fn visible_sequenced_camera(&self) -> Option<crate::camera::SavedCamera> {
        self.preview_frame()
            .filter(|_| self.dope.preview_shot)
            .and_then(|frame| self.doc.scene.camera_at(frame))
    }

    fn capture_sheet_key(&mut self, track: Track, frame: u32, viewport_camera: bool) {
        if self.sim.is_some() {
            return;
        }
        let visible_shot = self.visible_sequenced_camera();
        if viewport_camera && visible_shot.is_none()
            && self.camera.projection != crate::camera::Projection::Perspective
        {
            self.dope.status = "Switch to Perspective to key the viewport camera.".into();
            return;
        }
        self.animation_playing = false;
        let at = KeyRef { track, frame };
        let easing = dope::get(&self.doc.scene, at).map_or(KeyEasing::Linear, DKey::easing);
        let key = match track {
            Track::Object(i) => {
                let Some(object) = self.doc.scene.objects.get(i) else {
                    return;
                };
                if object.volume.is_some() {
                    self.dope.status = "Volumes cannot be keyframed.".into();
                    return;
                }
                let (position, rotation, size) = if self.animation_preview {
                    if let Some(DKey::Object(key)) = dope::get(&self.doc.scene, at) {
                        (key.position, key.rotation, key.size)
                    } else {
                        let (size, rotation, position) = object
                            .model_at(Some(frame as f32))
                            .to_scale_rotation_translation();
                        (position.to_array(), angles(rotation), size.to_array())
                    }
                } else {
                    (object.position, object.rotation, object.size)
                };
                DKey::Object(TransformKey {
                    frame,
                    position,
                    rotation,
                    size,
                    easing,
                })
            }
            Track::Camera => {
                let camera = if viewport_camera {
                    visible_shot.unwrap_or_else(|| self.camera.saved())
                } else if self.animation_preview {
                    self.doc
                        .scene
                        .camera_at(frame as f32)
                        .unwrap_or_else(|| self.camera.saved())
                } else {
                    self.doc
                        .scene
                        .shot_camera
                        .unwrap_or_else(|| self.camera.saved())
                };
                DKey::Camera(CameraKey {
                    frame,
                    camera,
                    easing,
                })
            }
            Track::Joint(i) => {
                let Some(joint) = self
                    .doc
                    .scene
                    .rig
                    .as_ref()
                    .and_then(|rig| rig.joints.get(i))
                else {
                    return;
                };
                let rotation = if let Some(DKey::Joint(existing)) = dope::get(&self.doc.scene, at) {
                    if self.animation_preview { existing.rotation } else { joint.rotation }
                } else if self.animation_preview && !joint.keys.is_empty() {
                    angles(joint.orientation_at(Some(frame as f32)))
                } else {
                    joint.rotation
                };
                DKey::Joint(RotationKey {
                    frame,
                    rotation,
                    easing,
                })
            }
        };
        self.fresh_key_edit();
        self.apply_key(at, key);
        if self.dope.status.is_empty() && dope::get(&self.doc.scene, at).is_some() {
            self.choose_key(at, false);
            if track == Track::Camera {
                self.dope.preview_shot = true;
            }
        }
    }

    pub fn delete_sheet_selection(&mut self) {
        if self.animation_playing {
            return;
        }
        let selected = std::mem::take(&mut self.dope.selection);
        if selected.is_empty() {
            return;
        }
        let before = self.doc.clone();
        for at in selected {
            dope::remove(&mut self.doc.scene, at);
        }
        if self.doc != before {
            self.remember_sheet_edit(before);
        }
        self.dope.drag = None;
    }

    pub(super) fn dope_sheet(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        self.dope
            .selection
            .retain(|key| dope::get(&self.doc.scene, *key).is_some());
        if self.sim.is_some() {
            ui.horizontal(|ui| {
                ui.label("Stop physics to edit Sequencer keys.");
                if ui.button("Stop physics").clicked() {
                    *action = Some(Action::Stop);
                }
                if ui.small_button("Close").clicked() {
                    self.timeline_open = false;
                }
            });
            return;
        }
        if self.dope.active.and_then(|track| self.sheet_track_label(track)).is_none() {
            self.dope.active = self.doc.selected.map(Track::Object)
                .filter(|track| self.sheet_track_label(*track).is_some()).or(Some(Track::Camera));
        }
        let end = self.animation_end();
        let frame = self.animation_frame.round().clamp(0., MAX_FRAME as f32) as u32;
        ui.horizontal_wrapped(|ui| {
            ui.strong("Sequencer");
            ui.separator();
            ui.weak("Dope Sheet");
            ui.add_space(4.);
            if ui
                .button(if self.animation_playing {
                    "Pause"
                } else {
                    "Play keys"
                })
                .clicked()
            {
                self.animation_playing = !self.animation_playing;
                if self.animation_playing {
                    self.animation_preview = true;
                    if self.animation_frame >= end as f32 {
                        self.animation_frame = 0.;
                    }
                }
            }
            if ui.button("Edit pose").clicked() {
                self.animation_preview = false;
                self.animation_playing = false;
                self.dope.selection.clear();
            }
            ui.checkbox(&mut self.dope.preview_shot, "Preview shot");
            let mut playhead = frame;
            if ui
                .add(
                    DragValue::new(&mut playhead)
                        .range(0..=MAX_FRAME)
                        .prefix("Frame "),
                )
                .changed()
            {
                self.animation_frame = playhead as f32;
                self.animation_preview = true;
                self.animation_playing = false;
            }
            if ui.small_button("Fit").clicked() {
                self.dope.start = 0;
                self.dope.span = end.max(frame).max(24);
            }
            if ui.small_button("Zoom in").clicked() {
                self.dope.span = (self.dope.span / 2).max(12);
                self.dope.start = frame
                    .saturating_sub(self.dope.span / 2)
                    .min(MAX_FRAME - self.dope.span);
            }
            if ui.small_button("Zoom out").clicked() {
                self.dope.span = (self.dope.span * 2).min(MAX_FRAME);
                self.dope.start = frame
                    .saturating_sub(self.dope.span / 2)
                    .min(MAX_FRAME - self.dope.span);
            }
            ui.add(
                DragValue::new(&mut self.dope.start)
                    .range(0..=MAX_FRAME - self.dope.span)
                    .prefix("View from "),
            );
            if ui.small_button("Close").clicked() {
                self.timeline_open = false;
                self.dope.drag = None;
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.dope.filter)
                    .hint_text("Filter tracks")
                    .desired_width(140.),
            );
            ui.checkbox(&mut self.dope.keyed_only, "Keyed only");
            if let Some(track) = self.dope.active {
                if ui.button("Set key at playhead")
                    .on_hover_text("Captures the active track here. Pauses playback if needed.")
                    .clicked()
                {
                    self.capture_sheet_key(track, frame, false);
                }
            }
            ui.menu_button("Key options", |ui| {
                if let Some(track) = self.doc.selected.map(Track::Object).filter(|track| Some(*track) != self.dope.active) {
                    if let Some(label) = self.sheet_track_label(track) {
                        if ui.button(format!("Key selected actor: {label}")).clicked() {
                            self.capture_sheet_key(track, frame, false);
                            ui.close_menu();
                        }
                    }
                }
                let previewing_shot = self.visible_sequenced_camera().is_some();
                if previewing_shot && ui.button("Aim viewport camera instead").clicked() {
                    self.dope.preview_shot = false;
                    self.animation_playing = false;
                    ui.close_menu();
                }
                if !previewing_shot && self.camera.projection != crate::camera::Projection::Perspective {
                    if ui.button("Switch to Perspective for camera keys").clicked() {
                        *action = Some(Action::Projection(crate::camera::Projection::Perspective));
                        ui.close_menu();
                    }
                } else if ui.button("Key visible camera")
                    .on_hover_text("Captures the camera pose currently shown in the viewport.")
                    .clicked()
                {
                    self.capture_sheet_key(Track::Camera, frame, true);
                    ui.close_menu();
                }
                if self.doc.scene.rig.is_none() && ui.button("Add Practice Rig").clicked() {
                    *action = Some(Action::AddPracticeRig);
                    ui.close_menu();
                }
            });
            if ui
                .add_enabled(
                    !self.dope.selection.is_empty(),
                    Button::new("Delete selected"),
                )
                .on_disabled_hover_text("Select one or more key diamonds first.")
                .clicked()
            {
                self.animation_playing = false;
                *action = Some(Action::DeleteDopeKeys);
            }
        });
        let start = self.dope.start;
        let span = self.dope.span;
        let width = (ui.available_width() - LABEL - 16.).max(75.);
        let steps = [1, 2, 3, 6, 12, 24, 48, 96, 120, 240, 480, 960, 1920, 3840];
        let step = steps
            .into_iter()
            .find(|v| *v as f32 * width / span as f32 >= 37.)
            .unwrap_or(3840);
        let first = start.div_ceil(step) * step;
        ui.horizontal(|ui| {
            ui.add_sized([LABEL, ROW], Label::new("Track / property"));
            let (rect, response) =
                ui.allocate_exact_size(vec2(width, ROW), Sense::click_and_drag());
            ui.painter().rect_filled(rect, 2., FIELD);
            for tick in (first..=start + span).step_by(step as usize) {
                let x = frame_x(rect, tick, start, span);
                let align = if x > rect.right() - 32. {
                    Align2::RIGHT_TOP
                } else {
                    Align2::LEFT_TOP
                };
                ui.painter().text(
                    pos2(x, rect.top() + 3.),
                    align,
                    tick.to_string(),
                    FontId::monospace(11.),
                    MUTED,
                );
            }
            if let Some(pos) = response
                .interact_pointer_pos()
                .filter(|_| response.clicked() || response.dragged())
            {
                self.animation_frame = frame_at(rect, pos.x, start, span) as f32;
                self.animation_preview = true;
                self.animation_playing = false;
            }
        });
        let mut rows = vec![(Track::Camera, "Shot Camera   |   pose".to_owned())];
        rows.extend(
            self.doc
                .scene
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| o.volume.is_none())
                .map(|(i, o)| (Track::Object(i), format!("{}   |   TRS", o.name))),
        );
        if let Some(rig) = &self.doc.scene.rig {
            rows.extend(
                rig.joints
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (Track::Joint(i), format!("Rig › {}   |   R", b.name))),
            );
        }
        let query = self.dope.filter.trim().to_lowercase();
        let keyed_only = self.dope.keyed_only;
        ScrollArea::vertical()
            .id_salt("native_dope_rows")
            .max_height(174.)
            .min_scrolled_height(72.)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (track, label) in rows {
                    let frames = dope::frames(&self.doc.scene, track);
                    if (!query.is_empty() && !label.to_lowercase().contains(&query))
                        || (keyed_only && frames.is_empty())
                    {
                        continue;
                    }
                    ui.push_id(track, |ui| {
                        ui.horizontal(|ui| {
                            let button = ui.add_sized(
                                [LABEL, ROW],
                                Button::new(&label)
                                    .selected(self.dope.active == Some(track))
                                    .truncate(),
                            );
                            if button.on_hover_text(&label).clicked() {
                                self.dope.selection.clear();
                                self.choose_track(track);
                            }
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(width, ROW), Sense::click_and_drag());
                            let p = ui.painter_at(rect);
                            p.rect_filled(
                                rect,
                                2.,
                                if self.dope.active == Some(track) {
                                    SELECT
                                } else {
                                    PANEL
                                },
                            );
                            for tick in (first..=start + span).step_by(step as usize) {
                                let x = frame_x(rect, tick, start, span);
                                p.vline(x, rect.y_range(), Stroke::new(1_f32, FIELD));
                            }
                            if (start..=start + span).contains(&frame) {
                                p.vline(
                                    frame_x(rect, frame, start, span),
                                    rect.y_range(),
                                    Stroke::new(1_f32, BLUE),
                                );
                            }
                            for &key in &frames {
                                let at = KeyRef { track, frame: key };
                                let selected = self.dope.selection.contains(&at);
                                let visible = if selected {
                                    self.dope
                                        .drag
                                        .and_then(|drag| key.checked_add_signed(drag.delta))
                                        .unwrap_or(key)
                                } else {
                                    key
                                };
                                if !(start..=start + span).contains(&visible) {
                                    continue;
                                }
                                let x = frame_x(rect, visible, start, span);
                                let y = rect.center().y;
                                let tint = if selected {
                                    Color32::WHITE
                                } else {
                                    match track {
                                        Track::Camera => BLUE,
                                        Track::Object(_) => GOLD,
                                        Track::Joint(_) => GREEN,
                                    }
                                };
                                p.add(Shape::convex_polygon(
                                    vec![
                                        pos2(x, y - 5.),
                                        pos2(x + 5., y),
                                        pos2(x, y + 5.),
                                        pos2(x - 5., y),
                                    ],
                                    tint,
                                    Stroke::NONE,
                                ));
                            }
                            let at_marker = |pos: Pos2| {
                                frames
                                    .iter()
                                    .copied()
                                    .filter(|f| {
                                        (start..=start + span).contains(f)
                                            && (frame_x(rect, *f, start, span) - pos.x).abs() <= 7.
                                    })
                                    .min_by(|a, b| {
                                        (frame_x(rect, *a, start, span) - pos.x).abs().total_cmp(
                                            &(frame_x(rect, *b, start, span) - pos.x).abs(),
                                        )
                                    })
                            };
                            if let Some(pos) = response
                                .interact_pointer_pos()
                                .filter(|_| response.clicked_by(PointerButton::Primary))
                            {
                                let extend = ui.input(|i| i.modifiers.shift || i.modifiers.command);
                                if let Some(f) = at_marker(pos) {
                                    self.choose_key(KeyRef { track, frame: f }, extend);
                                } else {
                                    self.choose_track(track);
                                    if !extend {
                                        self.dope.selection.clear();
                                    }
                                    self.animation_frame =
                                        frame_at(rect, pos.x, start, span) as f32;
                                    self.animation_preview = true;
                                    self.animation_playing = false;
                                }
                            }
                            if let Some(f) = ui
                                .input(|i| i.pointer.press_origin())
                                .filter(|_| response.drag_started_by(PointerButton::Primary))
                                .and_then(at_marker)
                            {
                                let key = KeyRef { track, frame: f };
                                if !self.dope.selection.contains(&key) {
                                    let extend =
                                        ui.input(|i| i.modifiers.shift || i.modifiers.command);
                                    self.choose_key(key, extend);
                                } else {
                                    self.choose_track(track);
                                    self.animation_frame = f as f32;
                                    self.animation_playing = false;
                                    self.animation_preview = true;
                                }
                                self.dope.drag = Some(Drag {
                                    anchor: key,
                                    delta: 0,
                                });
                            }
                            if let Some(pos) = response
                                .interact_pointer_pos()
                                .filter(|_| response.dragged_by(PointerButton::Primary))
                            {
                                let target = frame_at(rect, pos.x, start, span);
                                if let Some(drag) = self
                                    .dope
                                    .drag
                                    .as_mut()
                                    .filter(|drag| drag.anchor.track == track)
                                {
                                    drag.delta = target as i32 - drag.anchor.frame as i32;
                                } else if self.dope.drag.is_none() {
                                    self.animation_frame = target as f32;
                                    self.animation_preview = true;
                                    self.animation_playing = false;
                                }
                            }
                            if response.drag_stopped_by(PointerButton::Primary)
                                && self
                                    .dope
                                    .drag
                                    .is_some_and(|drag| drag.anchor.track == track)
                            {
                                let drag = self.dope.drag.take().unwrap();
                                self.retime_selection(drag.delta);
                            }
                        })
                    });
                }
            });
        if !ui.input(|i| i.pointer.primary_down()) {
            self.dope.drag = None;
        }
        let representative = self
            .dope
            .selection
            .iter()
            .find(|key| Some(key.track) == self.dope.active)
            .or_else(|| self.dope.selection.first())
            .copied();
        self.key_inspector(ui, representative);

        if self.dope.status.is_empty() {
            ui.weak(
                "Click to scrub · Shift/Ctrl-click to select more keys · Drag diamonds to retime.",
            );
        } else {
            ui.colored_label(GOLD, &self.dope.status);
        }
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_sequencer_controls(&mut self) {
        use crate::camera::Projection;
        self.load_animation_lab();
        let track = Track::Joint(0);
        let frame = 17;
        let at = KeyRef { track, frame };
        let rest = self.doc.scene.rig.as_ref().unwrap().joints[0].rotation;
        let sampled = self.doc.scene.rig.as_ref().unwrap().joints[0].orientation_at(Some(frame as f32));
        self.animation_frame = frame as f32;
        self.animation_playing = true;
        self.capture_sheet_key(track, frame, false);
        assert!(!self.animation_playing && self.animation_preview && self.dope.selection.contains(&at));
        let DKey::Joint(key) = dope::get(&self.doc.scene, at).unwrap() else { panic!("joint key"); };
        assert!(sampled.dot(crate::stage::orientation(key.rotation)).abs() > 0.9999);
        assert_eq!(self.doc.scene.rig.as_ref().unwrap().joints[0].rotation, rest);

        let visible = self.visible_sequenced_camera().unwrap();
        assert_ne!(visible, self.camera.saved());
        self.capture_sheet_key(Track::Camera, frame, true);
        let at = KeyRef { track: Track::Camera, frame };
        let DKey::Camera(key) = dope::get(&self.doc.scene, at).unwrap() else { panic!("camera key"); };
        assert_eq!(key.camera, visible);

        self.dope.preview_shot = false;
        self.camera.projection = Projection::Top;
        self.capture_sheet_key(Track::Camera, frame + 1, true);
        assert!(dope::get(&self.doc.scene, KeyRef { frame: frame + 1, ..at }).is_none());
        self.camera.projection = Projection::Perspective;
        self.camera.focus.x += 1.;
        let viewport = self.camera.saved();
        self.capture_sheet_key(Track::Camera, frame, true);
        let DKey::Camera(key) = dope::get(&self.doc.scene, at).unwrap() else { panic!("camera key"); };
        assert_eq!(key.camera, viewport);
        self.choose_track(track);
        self.dope.selection.clear();
        self.dope.status.clear();
        self.doc.scene.validate().unwrap();
    }

    fn key_inspector(&mut self, ui: &mut Ui, representative: Option<KeyRef>) {
        let Some(at) = representative else {
            if let Some(Track::Joint(i)) = self.dope.active {
                if self.animation_preview {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Key and edit joint here").clicked() {
                            let frame = self.animation_frame.round().clamp(0., MAX_FRAME as f32) as u32;
                            self.capture_sheet_key(Track::Joint(i), frame, false);
                        }
                        if ui.button("Edit rest rotation").clicked() {
                            self.animation_playing = false;
                            self.animation_preview = false;
                        }
                    });
                } else if let Some(joint) = self.doc.scene.rig.as_mut().and_then(|rig| rig.joints.get_mut(i)) {
                    ui.horizontal_wrapped(|ui| {
                        axis_values(ui, "Rest rotation", &mut joint.rotation, -360. ..=360.);
                    });
                }
            }
            return;
        };
        let Some(original) = dope::get(&self.doc.scene, at) else {
            return;
        };
        let mut key = original;
        let mut ease = key.easing();
        let mut requested = at.frame;
        if self.animation_playing {
            if ui.button("Pause on selected key to edit").clicked() {
                self.animation_playing = false;
                self.animation_frame = at.frame as f32;
            } else {
                return;
            }
        }
        ui.scope(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{} selected",self.dope.selection.len()));
                ui.add(DragValue::new(&mut requested).range(0..=MAX_FRAME).prefix("Move to "));
                ComboBox::from_id_salt("native_key_easing").selected_text(ease.label()).show_ui(ui,|ui| {
                    for value in KeyEasing::ALL {
                        ui.selectable_value(&mut ease,value,value.label()).on_hover_text(value.description());
                    }
                }).response.on_hover_text("Outgoing interpolation, applied to all selected keys");
            });
            if self.dope.selection.len()==1 {
                ui.horizontal_wrapped(|ui| match &mut key {
                    DKey::Object(o)=> {
                        axis_values(ui,"Position",&mut o.position,-1000. ..=1000.);
                        axis_values(ui,"Rotation",&mut o.rotation,-360. ..=360.);
                        let sphere=matches!(at.track,Track::Object(i) if self.doc.scene.objects[i].shape==crate::scene::Shape::Sphere);
                        if sphere {
                            if ui.add(DragValue::new(&mut o.size[0]).range(0.05..=100.).speed(0.03).prefix("Size ")).changed() {
                                o.size=[o.size[0];3];
                            }
                        } else { axis_values(ui,"Scale",&mut o.size,0.05..=100.); }
                    }
                    DKey::Camera(k)=> {
                        axis_values(ui,"Focus",&mut k.camera.focus,-10_000. ..=10_000.);
                        let mut yaw=k.camera.yaw.to_degrees();
                        let mut pitch=k.camera.pitch.to_degrees();
                        if ui.add(DragValue::new(&mut yaw).range(-180. ..=180.).prefix("Yaw ")).changed() {k.camera.yaw=yaw.to_radians();}
                        if ui.add(DragValue::new(&mut pitch).range(-89.9..=89.9).prefix("Pitch ")).changed() {k.camera.pitch=pitch.to_radians();}
                        ui.add(DragValue::new(&mut k.camera.radius).range(0.4..=750.).prefix("Distance ").speed(0.25));
                    }
                    DKey::Joint(k)=>axis_values(ui,"Local rotation",&mut k.rotation,-360. ..=360.),
                });
            }
        });
        if key != original {
            self.apply_key(at, key);
        }
        if ease != original.easing() {
            self.fresh_key_edit();
            for key in &self.dope.selection {
                if let Some(value) = dope::get(&self.doc.scene, *key) {
                    dope::put(&mut self.doc.scene, *key, value.with_easing(ease));
                }
            }
        }
        if requested != at.frame {
            self.retime_selection(requested as i32 - at.frame as i32);
        }
    }
}

use crate::{
    camera::{Camera, FlyMotion, Projection},
    editor::Editor,
    landscape::Brush,
    render::{Item, View},
    ui::{Tool, AXES},
};
use eframe::egui::*;
use glam::Vec3;
use std::sync::Arc;

pub struct AxisDrag {
    axis: usize,
    velocity: Vec2,
    raw: f32,
}

impl AxisDrag {
    fn drag(&mut self, delta: Vec2, snap: Option<f32>) -> f32 {
        // Keep sub-grid motion so slow drags can cross a snap threshold.
        self.raw =
            (self.raw + delta.dot(self.velocity) / self.velocity.length_sq()).clamp(-1000., 1000.);
        snap.map_or(self.raw, |step| (self.raw / step).round() * step)
    }
}

fn lens_source(ndc: glam::Vec2, amount: f32) -> glam::Vec2 {
    let k = 0.09 * amount;
    ndc * ((1. + k * ndc.length_squared()) / (1. + 2. * k.max(0.)))
}

// The scene underneath each stylized pixel is sampled at the center of the
// same framebuffer block as the fullscreen pass. Guides stay unpixelated.
fn pick_source(ndc: glam::Vec2, pixels: glam::Vec2, pixelation: f32, distortion: f32) -> glam::Vec2 {
    if pixelation <= 1. {
        return lens_source(ndc, distortion);
    }
    let block = pixelation.round().max(2.);
    let p = (ndc * 0.5 + 0.5) * pixels;
    let p = ((p / block).floor() + 0.5) * block / pixels;
    lens_source(p * 2. - 1., distortion).clamp(glam::Vec2::splat(-1.), glam::Vec2::ONE)
}

// Invert the compositor's monotonic radial mapping for guide/gizmo projection.
fn lens_output(ndc: glam::Vec2, amount: f32) -> glam::Vec2 {
    let k = 0.09 * amount;
    if k == 0. || ndc.length_squared() < 1e-10 {
        return ndc;
    }
    let r_src = ndc.length();
    let target = r_src * (1. + 2. * k.max(0.));
    let mut r = target.min(1.6);
    for _ in 0..7 {
        r -= (r * (1. + k * r * r) - target) / (1. + 3. * k * r * r).max(0.16);
        r = r.clamp(0., 1.6);
    }
    ndc * (r / r_src)
}

fn screen(point: Vec3, vp: glam::Mat4, rect: Rect, distortion: f32) -> Option<Pos2> {
    let pos = vp * point.extend(1.);
    if pos.w <= 0. {
        return None;
    }
    let ndc = lens_output(glam::vec2(pos.x, pos.y) / pos.w, distortion);
    Some(rect.center() + vec2(ndc.x * rect.width(), -ndc.y * rect.height()) * 0.5)
}

fn fly_controls(ui: &Ui, res: &Response, camera: &mut Camera, speed: f32, allowed: bool) -> bool {
    // Store the capture independently of egui's drag threshold so holding
    // RMB with a stationary pointer still starts flying with WASD.
    let fly_id = Id::new("r3f_viewport_fly_navigation");
    let (rmb_pressed, rmb_down, focused, dt, look, axis, sprint) = ui.input(|i| {
        let axis = |positive, negative| {
            i.key_down(positive) as i32 as f32 - i.key_down(negative) as i32 as f32
        };
        (
            i.pointer.secondary_pressed(),
            i.pointer.secondary_down(),
            i.focused,
            i.stable_dt,
            i.pointer.delta(),
            glam::vec3(
                axis(Key::D, Key::A),
                axis(Key::E, Key::Q),
                axis(Key::W, Key::S),
            ),
            i.modifiers.shift,
        )
    });
    let fly_allowed =
        allowed && camera.projection == Projection::Perspective && focused && rmb_down;
    let mut fly = ui.data_mut(|data| data.get_temp::<FlyMotion>(fly_id));
    if rmb_pressed {
        fly = (fly_allowed && res.contains_pointer()).then(FlyMotion::default);
    }
    let flying = fly_allowed && fly.is_some();
    if flying {
        let flight = fly.as_mut().unwrap();
        // Ignore the pointer travel that brought the cursor into the viewport
        // just before this press. Subsequent deltas turn about the camera eye.
        if !rmb_pressed && look != Vec2::ZERO {
            camera.pilot_look(glam::vec2(look.x, look.y) * speed);
        }
        flight.step(camera, axis, 7. * speed * if sprint { 2.5 } else { 1. }, dt);
        ui.data_mut(|data| data.insert_temp(fly_id, *flight));
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        ui.ctx().request_repaint();
    } else {
        ui.data_mut(|data| data.remove::<FlyMotion>(fly_id));
    }
    flying
}

impl Editor {
    pub fn viewport(&mut self, ui: &mut Ui) {
        let available = ui.available_rect_before_wrap().intersect(ui.clip_rect());
        let (rect, res) = ui.allocate_exact_size(available.size(), Sense::click_and_drag());
        if !rect.is_positive() {
            return;
        }
        let game_view = self.workspace.game_view;
        let preview = self.preview_frame();
        let fracture_active = !game_view && self.fracture_draft_active();
        let shot_preview = preview
            .filter(|_| self.dope.preview_shot)
            .and_then(|frame| self.doc.scene.camera_at(frame))
            .map(crate::camera::Camera::from);
        let piloting = self.free_camera.is_some() || shot_preview.is_some();
        let aiming_sun = self.sim.is_none() && !game_view && !piloting
            && self.dragging.is_none() && !ui.ctx().wants_keyboard_input() && res.hovered()
            && ui.input(|i| i.modifiers.ctrl && !i.modifiers.alt && i.key_down(Key::L));
        if aiming_sun {
            let delta = ui.input(|i| i.pointer.delta());
            self.doc.scene.lighting.aim_sun(delta.x * 0.24, -delta.y * 0.24);
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            if delta != Vec2::ZERO {
                ui.ctx().request_repaint();
            }
        }
        let start_eye = self.camera.eye();
        let speed = self.workspace.speed;
        let flying = fly_controls(
            ui,
            &res,
            &mut self.camera,
            speed,
            !piloting && !aiming_sun && self.dragging.is_none(),
        );
        if res.dragged_by(PointerButton::Secondary)
            && (self.free_camera.is_some() || self.pilot_moving)
            && shot_preview.is_none()
        {
            let drag = res.drag_delta();
            self.camera.pilot_look(glam::vec2(drag.x, drag.y) * speed);
            let movement = ui.input(|i| {
                let axis = |up, down| i.key_down(up) as i32 as f32 - i.key_down(down) as i32 as f32;
                let v = glam::vec3(
                    axis(Key::D, Key::A),
                    axis(Key::E, Key::Q),
                    axis(Key::S, Key::W),
                );
                v.normalize_or_zero() * i.stable_dt * 7. * speed
            });
            self.camera.focus += self.camera.view().inverse().transform_vector3(movement);
            self.pilot_moving |= drag != Vec2::ZERO || movement != Vec3::ZERO;
            ui.ctx().request_repaint();
        } else if self.pilot_moving && !ui.input(|i| i.pointer.secondary_down()) {
            self.pilot_moving = false;
            if piloting {
                self.commit_pilot();
            }
        }
        let aspect = rect.aspect_ratio();
        let view_camera = shot_preview.unwrap_or(self.camera);
        let vp = view_camera.vp(aspect);
        let mut lighting = self.doc.scene.lighting;
        let (post, cull_distance) = if view_camera.projection == Projection::Perspective {
            crate::spatial::settings_at(&self.doc.scene.objects, view_camera.eye(), lighting.post)
        } else {
            (lighting.post, None)
        };
        lighting.post = post;
        let render_lens = self.shading == crate::render::Shading::Lit
            && self.workspace.show_post
            && post.enabled;
        let distortion = if render_lens { post.lens_distortion } else { 0. };
        let pixelation = if render_lens { post.pixelation } else { 0. };
        let scale = ui.ctx().pixels_per_point();
        let pixels = glam::vec2(
            (rect.right() * scale).round() - (rect.left() * scale).round(),
            (rect.bottom() * scale).round() - (rect.top() * scale).round(),
        ).max(glam::Vec2::ONE);
        let source = |point: glam::Vec2| pick_source(point, pixels, pixelation, distortion);
        let pointer = res.interact_pointer_pos().or_else(|| res.hover_pos());
        // Latch Alt+LMB at the start of the gesture so releasing Alt midway
        // cannot turn an orbit into a sculpt stroke or a gizmo drag.
        let orbit_id = res.id.with("alt_orbit");
        let (pressed, down, alt) = ui.input(|i| (
            i.pointer.primary_pressed(), i.pointer.primary_down(), i.modifiers.alt
        ));
        if pressed {
            ui.data_mut(|d| d.insert_temp(orbit_id, alt && res.contains_pointer()));
        }
        let alt_orbit = !piloting && self.camera.projection == Projection::Perspective
            && ui.data_mut(|d| d.get_temp::<bool>(orbit_id).unwrap_or(false));
        if !down {
            ui.data_mut(|d| d.remove::<bool>(orbit_id));
        }
        let brushing = !aiming_sun && !alt_orbit && !game_view
            && self.brush != Brush::Off
            && self.landscape_panel
            && self.sim.is_none()
            && preview.is_none()
            && !piloting
            && self.doc.scene.landscape.is_some();
        let hit = if brushing {
            pointer
                .filter(|point| rect.contains(*point))
                .and_then(|point| {
                    let delta = (point - rect.center()) / rect.size();
                    let (origin, ray) = self.camera.ray(
                        source(glam::vec2(delta.x * 2., -2. * delta.y)),
                        aspect,
                    );
                    self.doc.scene.landscape.as_ref()?.ray_hit(origin, ray)
                })
        } else {
            None
        };
        if let Some(point) = hit {
            let (pressed, down, moved, dt) = ui.input(|i| (
                i.pointer.primary_pressed(), i.pointer.primary_down(),
                i.pointer.delta().length_sq() > 0.01, i.stable_dt.clamp(1. / 120., 1. / 30.),
            ));
            let start = pressed && res.hovered();
            let continuous = down && self.has_landscape_stroke() && self.brush_applies_without_moving();
            let moved_stroke = res.dragged_by(PointerButton::Primary) && moved;
            if !flying && (start || continuous || moved_stroke) {
                self.landscape_dab(point, dt);
                ui.ctx().request_repaint();
            }
        }
        let tool = self.workspace.tool;
        let mut paths = Vec::new();
        let mut active = None;
        let drag_start = !aiming_sun && !alt_orbit && !flying && res.drag_started_by(PointerButton::Primary);
        let cursor = if drag_start {
            ui.input(|i| i.pointer.press_origin())
        } else {
            pointer
        };
        let mut closest = 8.;
        if let Some(index) = self.doc.selected.filter(|i| {
            self.sim.is_none()
                && preview.is_none()
                && !piloting
                && !brushing
                && !flying
                && !game_view
                && !fracture_active
                && tool != Tool::Select
                && !self.workspace.hidden.contains(i)
        }) {
            let object = &self.doc.scene.objects[index];
            let center = Vec3::from(object.position);
            if let Some(start) = screen(center, vp, rect, distortion) {
                let axes = [Vec3::X, Vec3::Y, Vec3::Z];
                for (axis, direction) in axes.into_iter().enumerate() {
                    let local_axis = if tool == Tool::Scale {
                        object.orientation() * direction
                    } else {
                        direction
                    };
                    let Some(end) = screen(center + local_axis, vp, rect, distortion) else {
                        continue;
                    };
                    let vel = end - start;
                    let (path, value) = if tool == Tool::Rotate {
                        // Each ring rotates the corresponding intrinsic XYZ Euler component.
                        let [x, y, _] = object.rotation.map(f32::to_radians);
                        let mut basis = glam::Quat::IDENTITY;
                        if axis >= 1 {
                            basis *= glam::Quat::from_rotation_x(x);
                        }
                        if axis == 2 {
                            basis *= glam::Quat::from_rotation_y(y);
                        }
                        let u = basis * axes[(axis + 1) % 3];
                        let v = basis * axes[(axis + 2) % 3];
                        let depth = (vp * center.extend(1.)).w;
                        let radius =
                            2. * depth * 74. / (rect.height() * vp.row(1).truncate().length());
                        let ring = (0..=96)
                            .filter_map(|n| {
                                let angle = n as f32 * std::f32::consts::TAU / 96.;
                                screen(
                                    center + (u * angle.cos() + v * angle.sin()) * radius,
                                    vp,
                                    rect,
                                    distortion,
                                )
                            })
                            .collect::<Vec<_>>();
                        (ring, object.rotation[axis])
                    } else {
                        if vel.length() < 2. {
                            continue;
                        }
                        (
                            vec![start, start + vel.normalized() * 79.],
                            if tool == Tool::Scale {
                                object.size[axis]
                            } else {
                                object.position[axis]
                            },
                        )
                    };
                    if let Some(pos) = cursor {
                        for pair in path.windows(2) {
                            let delta = pair[1] - pair[0];
                            if delta.length_sq() < 0.001 {
                                continue;
                            }
                            let offset = pos - pair[0];
                            let t = (offset.dot(delta) / delta.length_sq())
                                .clamp(if tool == Tool::Rotate { 0. } else { 0.12 }, 1.);
                            let distance = (offset - delta * t).length();
                            if distance < closest {
                                closest = distance;
                                active = Some(axis);
                                if drag_start {
                                    let velocity = if tool == Tool::Rotate {
                                        delta.normalized() * 1.3
                                    } else {
                                        vel
                                    };
                                    self.dragging = Some(AxisDrag {
                                        axis,
                                        velocity,
                                        raw: value,
                                    });
                                }
                            }
                        }
                    }
                    paths.push((axis, path));
                }
            }
        }
        if res.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            self.dragging = None;
        }
        if !aiming_sun && res.clicked() && active.is_none() && self.sim.is_none() && !alt_orbit && !brushing && !flying {
            if let Some(point) = pointer {
                let uv = (point - rect.center()) / rect.size();
                let (origin, ray) = view_camera.ray(
                    source(glam::vec2(uv.x * 2., -uv.y * 2.)),
                    aspect,
                );
                if fracture_active {
                    let picked = self
                        .fracture_preview()
                        .into_iter()
                        .flatten()
                        .filter_map(|(n, o, _)| {
                            o.hit(origin, ray, None).map(|distance| (n, distance))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(n, _)| n);
                    self.workspace
                        .fracture
                        .pick(picked, ui.input(|i| i.modifiers.command));
                } else {
                    let eligible = self
                        .doc
                        .scene
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| !self.workspace.hidden.contains(i));
                    let hit = eligible
                        .clone()
                        .filter(|(_, o)| o.volume.is_none())
                        .filter(|(_, o)| {
                            crate::spatial::in_range(
                                view_camera.eye(),
                                o.model_at(preview),
                                cull_distance,
                            )
                        })
                        .filter_map(|(i, o)| o.hit(origin, ray, preview).map(|t| (i, t)))
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    let hit = hit.or_else(|| {
                        if game_view {
                            None
                        } else {
                            eligible
                                .filter(|(_, o)| o.volume.is_some())
                                .filter_map(|(i, o)| o.hit(origin, ray, None).map(|t| (i, t)))
                                .min_by(|a, b| a.1.total_cmp(&b.1))
                        }
                    });
                    self.doc.selected = hit.map(|(index, _)| index);
                }
            }
        }
        if res.hovered() && !piloting && !flying {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            self.camera.radius = (self.camera.radius
                * (-scroll * 0.0025 * self.workspace.speed).exp())
            .clamp(0.4, 750.);
        }
        let drag = res.drag_delta();
        if !piloting && !flying && res.dragged_by(PointerButton::Middle) {
            self.camera
                .pan(glam::vec2(drag.x, drag.y) * speed / rect.width());
        } else if let (Some(handle), Some(i)) = (&mut self.dragging, self.doc.selected) {
            let obj = &mut self.doc.scene.objects[i];
            match tool {
                Tool::Select => {}
                Tool::Move => obj.position[handle.axis] = handle.drag(drag, self.snap),
                Tool::Rotate => {
                    obj.rotation[handle.axis] = handle
                        .drag(drag, self.workspace.angle_snap)
                        .clamp(-360., 360.)
                }
                Tool::Scale => {
                    let size = handle
                        .drag(drag, self.workspace.scale_snap)
                        .clamp(0.05, 100.);
                    if obj.shape == crate::scene::Shape::Sphere {
                        obj.size = [size; 3];
                    } else {
                        obj.size[handle.axis] = size;
                    }
                }
            }
        } else if !aiming_sun && !piloting && !brushing && !flying && res.dragged_by(PointerButton::Primary) {
            if self.camera.projection == crate::camera::Projection::Perspective {
                self.camera.orbit_with_sensitivity(glam::vec2(drag.x, drag.y), self.workspace.orbit_speed);
            } else {
                self.camera
                    .pan(glam::vec2(drag.x, drag.y) * speed / rect.width());
            }
        }
        if self.dragging.is_some() || active.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        if self.sim.is_some() && self.camera.projection == Projection::Perspective && !piloting {
            let proposed = self.camera.eye();
            self.camera.focus +=
                crate::volumes::clip_camera(&self.doc.scene.objects, start_eye, proposed)
                    - proposed;
        }
        let shards = if fracture_active {
            self.fracture_preview()
        } else {
            None
        };
        let realtime = ui.input(|i| i.time);
        #[cfg(feature = "capture")]
        let capture_time = std::env::var("R3F_CAPTURE_WEATHER_TIME").ok().and_then(|s| s.parse::<f32>().ok());
        #[cfg(not(feature = "capture"))]
        let capture_time: Option<f32> = None;
        #[cfg(feature = "capture")]
        if let Ok(value) = std::env::var("R3F_CAPTURE_CLOUD_WIND") {
            let values: Vec<_> = value.split(',').filter_map(|v| v.parse::<f32>().ok()).collect();
            if let [speed, azimuth] = values.as_slice() {
                lighting.weather.wind_mps = *speed;
                lighting.weather.wind_azimuth = *azimuth;
            }
        }
        let weather_time = capture_time.or(preview.map(|frame| frame / 24.)).unwrap_or(realtime as f32);
        let wind = lighting.weather.wind();
        let cloud_advection = if let Some(t) = capture_time {
            wind.map(|speed| speed * t)
        } else {
            let drift_id = Id::new(("viewport_cloud_drift", self.path.as_deref(), &self.doc.scene.name));
            ui.ctx().data_mut(|d| {
                d.get_temp_mut_or_default::<crate::weather::CloudDrift>(drift_id).advance(realtime, wind)
            })
        };
        let live_clouds = lighting.cloud_cover > 0. && lighting.weather.wind_mps > 0.;
        if self.shading == crate::render::Shading::Lit && capture_time.is_none()
            && (live_clouds || (preview.is_none() && lighting.weather.animates())) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }
        let mut view = View {
            weather_time,
            cloud_advection,
            show_post: self.workspace.show_post,
            camera: shot_preview.unwrap_or(self.camera),
            grid: self.grid && !game_view,
            terrain_components: self.terrain_components && !game_view && self.landscape_panel,
            shading: self.shading,
            lighting,
            landscape: self.landscape_mesh(),
            items: self
                .doc
                .scene
                .objects
                .iter()
                .enumerate()
                .filter(|(n, o)| {
                    o.volume.is_none()
                        && !self.sim.as_ref().is_some_and(|sim| sim.is_destroyed(*n))
                        && !self.workspace.hidden.contains(n)
                        && !(shards.is_some() && self.doc.selected == Some(*n))
                })
                .filter_map(|(i, o)| {
                    let model = match &self.sim {
                        Some(sim) => sim.model(i),
                        None => o.model_at(preview),
                    };
                    crate::spatial::in_range(view_camera.eye(), model, cull_distance).then(|| {
                        Item {
                            model,
                            color: if self
                                .sim
                                .as_ref()
                                .is_some_and(|sim| sim.signal_tick(i).is_some())
                            {
                                [62, 255, 135]
                            } else {
                                o.color
                            },
                            shape: o.shape,
                            surface: o.material_surface(),
                            fracture_mesh: o.fracture_mesh.clone(),
                            selected: !game_view
                                && self.sim.is_none()
                                && self.doc.selected == Some(i),
                        }
                    })
                })
                .collect(),
        };
        if let Some(shards) = shards {
            view.items
                .extend(shards.into_iter().map(|(_, o, selected)| Item {
                    model: o.model(),
                    color: o.color,
                    shape: o.shape,
                    surface: o.material_surface(),
                            fracture_mesh: o.fracture_mesh.clone(),
                    selected,
                }));
        }
        if let Some(rig) = &self.doc.scene.rig {
            for (i, joint) in rig.evaluate(preview).into_iter().enumerate() {
                view.items.push(Item {
                    model: joint.model,
                    color: joint.color,
                    shape: crate::scene::Shape::Box,
                    surface: None,
                    fracture_mesh: None,
                    selected: !game_view
                        && self.dope.active == Some(crate::dope::Track::Joint(i))
                        && self.timeline_open,
                });
            }
        }
        let renderer = self.renderer.clone();
        let painter = ui.painter_at(rect);
        painter.add(PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let v = info.viewport_in_pixels();
                unsafe {
                    renderer.paint(
                        painter.gl(),
                        &view,
                        [v.left_px, v.from_bottom_px, v.width_px, v.height_px],
                        painter.intermediate_fbo(),
                    );
                }
            })),
        });
        if game_view {
            return;
        }
        for (i, o) in self.doc.scene.objects.iter().enumerate() {
            if o.volume.is_none() || self.workspace.hidden.contains(&i) {
                continue;
            }
            let model = o.model();
            let vertices: [Option<Pos2>; 8] = std::array::from_fn(|n| {
                let v = Vec3::new(
                    if n & 1 == 0 { -0.5 } else { 0.5 },
                    if n & 2 == 0 { -0.5 } else { 0.5 },
                    if n & 4 == 0 { -0.5 } else { 0.5 },
                );
                screen(model.transform_point3(v), vp, rect, distortion)
            });
            let selected = self.doc.selected == Some(i);
            let ink = if selected {
                Color32::from_rgb(249, 198, 110)
            } else {
                Color32::from_rgba_unmultiplied(99, 193, 237, 148)
            };
            for n in 0..8 {
                for bit in [1, 2, 4] {
                    if n & bit == 0 {
                        if let (Some(a), Some(b)) = (vertices[n], vertices[n | bit]) {
                            painter.line_segment(
                                [a, b],
                                Stroke::new(if selected { 2_f32 } else { 1_f32 }, ink),
                            );
                        }
                    }
                }
            }
        }
        if let (Some(point), Some(land)) = (hit, self.doc.scene.landscape.as_ref()) {
            let ring = (0..=64)
                .map(|i| {
                    let angle = i as f32 / 64. * std::f32::consts::TAU;
                    let x = point.x + angle.cos() * self.current_brush_radius();
                    let z = point.z + angle.sin() * self.current_brush_radius();
                    land.height(glam::vec2(x, z))
                        .and_then(|y| screen(glam::vec3(x, y + 0.04, z), vp, rect, distortion))
                })
                .collect::<Vec<_>>();
            for segment in ring.windows(2) {
                if let [Some(a), Some(b)] = segment {
                    painter.line_segment(
                        [*a, *b],
                        Stroke::new(2_f32, Color32::from_rgb(255, 217, 110)),
                    );
                }
            }
        }
        for (axis, path) in paths {
            let color =
                if active == Some(axis) || self.dragging.as_ref().is_some_and(|h| h.axis == axis) {
                    Color32::from_rgb(255, 215, 40)
                } else {
                    AXES[axis]
                };
            if tool == Tool::Rotate {
                painter.add(Shape::line(path, Stroke::new(2_f32, color)));
            } else {
                let start = path[0];
                let end = path[1];
                let dir = (end - start).normalized();
                painter.line_segment([start, end - dir * 5.], Stroke::new(1.6_f32, color));
                if tool == Tool::Scale {
                    painter.rect_filled(Rect::from_center_size(end, Vec2::splat(9.)), 1, color);
                } else {
                    let side = vec2(-dir.y, dir.x) * 4.;
                    let base = end - dir * 12.;
                    painter.add(Shape::convex_polygon(
                        vec![end, base + side, base - side],
                        color,
                        Stroke::NONE,
                    ));
                    painter.line_segment(
                        [end, base + side],
                        Stroke::new(1_f32, Color32::from_white_alpha(90)),
                    );
                }
                painter.circle_filled(start, 2.6, Color32::from_gray(225));
            }
        }
        if let Some(sim) = &self.sim {
            let enabled = self
                .doc
                .scene
                .objects
                .iter()
                .filter(|o| o.contact_signal)
                .count();
            if enabled > 0 {
                let active = sim.active_signals();
                let badge = rect.left_top() + vec2(12., 11.);
                let ink = if active > 0 {
                    Color32::from_rgb(106, 255, 155)
                } else {
                    Color32::LIGHT_GRAY
                };
                let text = format!(
                    "Contact signals: {active}/{enabled}   |   Begin contacts: {}",
                    sim.contact_starts
                );
                let galley = painter.layout_no_wrap(text, FontId::monospace(13.), ink);
                painter.rect_filled(
                    Rect::from_min_size(badge - vec2(5., 3.), galley.size() + vec2(10., 6.)),
                    4,
                    Color32::from_black_alpha(180),
                );
                painter.galley(badge, galley, ink);
            }
        }
        if piloting {
            painter.text(
                rect.left_top() + vec2(14., 14.),
                Align2::LEFT_TOP,
                if shot_preview.is_some() {
                    "Shot Camera Preview"
                } else {
                    "Piloting Shot Camera  |  Right-drag + WASD / Q E"
                },
                FontId::proportional(13.),
                Color32::WHITE,
            );
        }
        if !self.workspace.show_axes {
            return;
        }
        let origin = rect.left_bottom() + vec2(39., -37.);
        for (i, d) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            let axis = shot_preview
                .unwrap_or(self.camera)
                .view()
                .transform_vector3(d);
            let offset = vec2(axis.x, -axis.y);
            if offset.length_sq() < 0.001 {
                continue;
            }
            painter.line_segment(
                [origin, origin + offset * 23.],
                Stroke::new(2.0_f32, AXES[i]),
            );
            painter.text(
                origin + offset * 32.,
                Align2::CENTER_CENTER,
                ["X", "Y", "Z"][i],
                FontId::monospace(12.),
                AXES[i],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stationary_right_press_captures_wasd_until_release() {
        let ctx = Context::default();
        let cursor = pos2(100., 100.);
        let mut camera = Camera::default();
        let initial = camera;
        let mut time = 0.0;
        let mut frame = |camera: &mut Camera, events, focused| {
            time += 1. / 60.;
            let mut flying = false;
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400., 300.))),
                    time: Some(time),
                    focused,
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default()
                        .show(ctx, |ui| {
                            let (_, response) =
                                ui.allocate_exact_size(vec2(240., 180.), Sense::click_and_drag());
                            flying = fly_controls(ui, &response, camera, 1., true);
                        })
                        .inner
                },
            );
            flying
        };
        let button = |pressed| Event::PointerButton {
            pos: cursor,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let move_key = Event::Key {
            key: Key::W,
            physical_key: Some(Key::W),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        assert!(!frame(&mut camera, vec![Event::PointerMoved(cursor)], true));
        assert!(frame(
            &mut camera,
            vec![button(true), move_key.clone()],
            true
        ));
        assert!(frame(&mut camera, vec![], true));
        assert!(camera.eye().distance(initial.eye()) > 0.01);
        assert_eq!(camera.yaw, initial.yaw);
        let release = camera;
        assert!(!frame(&mut camera, vec![button(false)], true));
        assert_eq!(release, camera);
        assert!(!frame(&mut camera, vec![], true));
        assert_eq!(release, camera);
        assert!(frame(&mut camera, vec![button(true), move_key], true));
        let blur = camera;
        assert!(!frame(&mut camera, vec![], false));
        assert_eq!(blur, camera);
        assert!(!frame(&mut camera, vec![], true));
        assert_eq!(blur, camera);
    }

    #[test]
    fn snapping_accumulates_small_mouse_deltas() {
        let mut h = AxisDrag {
            axis: 0,
            velocity: vec2(100., 0.),
            raw: 0.,
        };
        assert_eq!(h.drag(vec2(5., 15.), Some(0.25)), 0.);
        assert_eq!(h.drag(vec2(5., -9.), Some(0.25)), 0.);
        assert_eq!(h.drag(vec2(5., 0.), Some(0.25)), 0.25);
        assert_eq!(h.drag(vec2(-30., 0.), Some(0.25)), -0.25);
        assert!((h.drag(vec2(0., 0.), None) + 0.15).abs() < 1e-6);
    }
    #[test]
    fn picker_maps_pixelated_blocks_before_lens_distortion() {
        let size = glam::vec2(1920., 1080.);
        let from_px = |p: glam::Vec2| p / size * 2. - 1.;
        let a = from_px(glam::vec2(103., 202.));
        let b = from_px(glam::vec2(108., 206.));
        let expected = lens_source(from_px(glam::vec2(105., 205.)), 0.35);
        assert!(pick_source(a, size, 10., 0.35).abs_diff_eq(expected, 0.000001));
        assert!(pick_source(b, size, 10., 0.35).abs_diff_eq(expected, 0.000001));
        assert_eq!(pick_source(a, size, 1., 0.35), lens_source(a, 0.35));
    }

    #[test]
    fn lens_warp_and_picker_round_trip_at_viewport_edges() {
        for strength in [-1., -0.5, 0., 0.5, 1.] {
            for x in -10..=10 {
                for y in -10..=10 {
                    let point = glam::vec2(x as f32, y as f32) * 0.1;
                    let source = lens_source(point, strength);
                    assert!(source.abs().max_element() <= 1.00001);
                    assert!((lens_output(source, strength) - point).length() < 0.0001);
                }
            }
        }
    }
}

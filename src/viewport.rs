use crate::{
    editor::Editor,
    render::{Item, View},
    ui::AXES,
};
use eframe::egui::*;
use glam::Vec3;
use std::sync::Arc;

fn screen(point: Vec3, vp: glam::Mat4, rect: Rect) -> Option<Pos2> {
    let pos = vp * point.extend(1.);
    if pos.w <= 0. {
        return None;
    }
    Some(rect.center() + vec2(pos.x * rect.width(), -pos.y * rect.height()) * (0.5 / pos.w))
}

impl Editor {
    pub fn viewport(&mut self, ui: &mut Ui) {
        let (rect, res) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        if !rect.is_positive() {
            return;
        }
        let aspect = rect.aspect_ratio();
        let vp = self.camera.vp(aspect);
        let pointer = res.interact_pointer_pos().or_else(|| res.hover_pos());
        let mut arrows = vec![];
        let mut active = None;
        if let Some(index) = self.doc.selected.filter(|_| self.sim.is_none()) {
            let center = Vec3::from(self.doc.scene.objects[index].position);
            if let Some(start) = screen(center, vp, rect) {
                for (axis, direction) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
                    if let Some(end) = screen(center + direction, vp, rect) {
                        let vel = end - start;
                        if vel.length() < 2. {
                            continue;
                        }
                        let delta = vel.normalized() * 82.;
                        let distance = |pos: Pos2| {
                            let offset = pos - start;
                            let along = offset.dot(delta) / delta.length_sq();
                            (offset - delta * along.clamp(0.14, 1.)).length()
                        };
                        let pos = if res.drag_started_by(PointerButton::Primary) {
                            ui.input(|i| i.pointer.press_origin())
                        } else {
                            pointer
                        };
                        if pos.is_some_and(|pos| distance(pos) < 9.) {
                            active = Some(axis);
                            if res.drag_started_by(PointerButton::Primary) {
                                self.dragging = Some((axis, vel));
                            }
                        }
                        arrows.push((axis, start, delta));
                    }
                }
            }
        }
        if res.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            self.dragging = None;
        }
        if res.clicked() && active.is_none() && self.sim.is_none() {
            if let Some(point) = pointer {
                let uv = (point - rect.center()) / rect.size();
                let ray = self.camera.ray(glam::vec2(uv.x * 2., -uv.y * 2.), aspect);
                self.doc.selected = self
                    .doc
                    .scene
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(n, o)| {
                        o.hit(self.camera.eye(), ray).map(|distance| (n, distance))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(index, _)| index);
            }
        }
        if res.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            self.camera.radius = (self.camera.radius * (-scroll * 0.0025).exp()).clamp(0.4, 750.);
        }
        let drag = res.drag_delta();
        if res.dragged_by(PointerButton::Middle) {
            self.camera.pan(glam::vec2(drag.x, drag.y) / rect.width());
        } else if let (Some((axis, velocity)), Some(i)) = (self.dragging, self.doc.selected) {
            let value = &mut self.doc.scene.objects[i].position[axis];
            *value = (*value + drag.dot(velocity) / velocity.length_sq()).clamp(-1000., 1000.);
        } else if res.dragged() {
            self.camera.orbit(glam::vec2(drag.x, drag.y));
        }
        if self.dragging.is_some() || active.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        let view = View {
            camera: self.camera,
            grid: self.grid,
            items: self
                .doc
                .scene
                .objects
                .iter()
                .enumerate()
                .map(|(i, o)| Item {
                    model: match &self.sim {
                        Some(sim) => sim.model(i, o.size),
                        None => o.model(),
                    },
                    color: o.color,
                    shape: o.shape,
                    selected: self.sim.is_none() && self.doc.selected == Some(i),
                })
                .collect(),
        };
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
        for (axis, start, delta) in arrows {
            let color = if active == Some(axis) || self.dragging.is_some_and(|(n, _)| n == axis) {
                Color32::WHITE
            } else {
                AXES[axis]
            };
            painter.arrow(
                start,
                delta,
                Stroke::new(4.8_f32, Color32::from_black_alpha(124)),
            );
            painter.arrow(start, delta, Stroke::new(2.6_f32, color));
            painter.circle_filled(start, 4., Color32::WHITE);
        }
        let origin = rect.right_bottom() - vec2(54., 52.);
        painter.circle_filled(origin, 40., Color32::from_black_alpha(52));
        for (i, d) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            let axis = self.camera.view().transform_vector3(d);
            let offset = vec2(axis.x, -axis.y);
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

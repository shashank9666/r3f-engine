use super::*;
use crate::{
    camera::{Camera, Projection},
    render::{Item, View},
    scene::CollisionShape,
};
use glam::{Mat4, Vec3};
use std::sync::Arc;

pub(crate) struct MeshInspector {
    pub(crate) open: bool,
    grid: bool,
    collision: bool,
    shading: Shading,
    camera: Camera,
}

impl Default for MeshInspector {
    fn default() -> Self {
        Self {
            open: false,
            grid: true,
            collision: false,
            shading: Shading::Lit,
            camera: Camera::default(),
        }
    }
}

fn preview_offset(object: &Object) -> Vec3 {
    let (center, half) = CollisionShape::bounds(object.shape, object.size.into());
    Vec3::Y * (half.y - center.y)
}

fn local_frame(object: &Object) -> Camera {
    let (center, half) = CollisionShape::bounds(object.shape, object.size.into());
    Camera {
        focus: center + preview_offset(object),
        radius: (half.length() * 3.2).clamp(0.4, 750.),
        yaw: 0.65,
        pitch: 0.23,
        ..Camera::default()
    }
}

fn collider_lines_for(object: &Object) -> Vec<[Vec3; 2]> {
    if object.collision_shape == CollisionShape::Automatic {
        if let Some(mesh) = &object.fracture_mesh {
            let size = Vec3::from(object.size);
            return mesh.faces.iter().flat_map(|f| (0..f.vertices.len()).map(|i| {
                [Vec3::from(f.vertices[i]) * size, Vec3::from(f.vertices[(i+1)%f.vertices.len()]) * size]
            })).collect();
        }
    }
    collider_lines(object.shape, object.collision_shape, object.size.into())
}

fn collider_lines(shape: Primitive, mode: CollisionShape, size: Vec3) -> Vec<[Vec3; 2]> {
    let (center, half) = CollisionShape::bounds(shape, size);
    if mode == CollisionShape::BoxBounds || shape == Primitive::Box {
        let points: [Vec3; 8] = std::array::from_fn(|i| {
            center
                + half
                    * Vec3::from_array(std::array::from_fn(|j| {
                        if i & (1 << j) == 0 {
                            -1.
                        } else {
                            1.
                        }
                    }))
        });
        let mut edges = Vec::new();
        for i in 0..8 {
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    edges.push([points[i], points[i | bit]]);
                }
            }
        }
        return edges;
    }
    let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z];
    let axes = [(x, y), (y, z), (z, x)];
    let mut edges = Vec::new();
    if let Some(sign) = shape.sphere_octant_sign() {
        let corner = -sign * size * crate::mesh_ops::OCTANT_ORIGIN;
        for (a, b) in axes {
            let at = |n: usize| {
                let t = n as f32 * std::f32::consts::FRAC_PI_2 / 16.;
                corner + sign * size * (a * t.cos() + b * t.sin()) * 0.5
            };
            edges.extend([[corner, at(0)], [corner, at(16)]]);
            edges.extend((0..16).map(|i| [at(i), at(i + 1)]));
        }
    } else {
        for (a, b) in axes {
            let at = |i: usize| {
                let t = i as f32 * std::f32::consts::TAU / 64.;
                (a * t.cos() + b * t.sin()) * size.x * 0.5
            };
            edges.extend((0..64).map(|i| [at(i), at(i + 1)]));
        }
    }
    edges
}

impl Editor {
    pub(crate) fn open_mesh_inspector(&mut self) {
        if let Some(source) = self
            .doc
            .selected
            .and_then(|i| self.doc.scene.objects.get(i))
            .filter(|o| o.volume.is_none())
        {
            self.workspace.mesh_inspector = MeshInspector {
                camera: local_frame(source),
                open: true,
                ..Default::default()
            };
        }
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_mesh_inspector(&mut self) {
        let mut fixture = Object::new(Primitive::Sphere, 1, Vec3::ZERO);
        fixture.color = [166, 178, 192];
        fixture.collision_shape = CollisionShape::BoxBounds;
        self.doc.scene.objects = vec![fixture];
        self.doc.selected = Some(0);
        self.open_mesh_inspector();
        self.workspace.mesh_inspector.collision = true;
        assert!(self.workspace.mesh_inspector.open);
    }

    pub(super) fn mesh_inspector_panel(&mut self, ctx: &Context, q: &mut Option<Action>) -> bool {
        if !self.workspace.mesh_inspector.open {
            return false;
        }
        let Some(index) = self
            .doc
            .selected
            .filter(|&i| i < self.doc.scene.objects.len())
        else {
            self.workspace.mesh_inspector.open = false;
            return false;
        };
        if ctx.input(|input| input.key_pressed(Key::Escape)) {
            self.workspace.mesh_inspector.open = false;
            return false;
        }
        let edit = self.sim.is_none() && !self.animation_preview;
        let mesh = &mut self.doc.scene.objects[index];
        let state = &mut self.workspace.mesh_inspector;
        let vertices = mesh.fracture_mesh.as_ref().map_or_else(|| self.renderer.mesh_vertex_count(mesh.shape), |m| m.triangle_count() * 3);
        let renderer = self.renderer.clone();
        if !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.modifiers.is_none() && i.key_pressed(Key::F)) {
                state.camera = local_frame(mesh);
            }
            if ctx.input(|i| i.modifiers.is_none() && i.key_pressed(Key::G)) {
                state.grid = !state.grid;
            }
        }

        TopBottomPanel::top("mesh editor toolbar")
            .frame(
                Frame::NONE
                    .fill(STRIP)
                    .inner_margin(Margin::symmetric(8, 6)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.x = 9.;
                ui.horizontal(|ui| {
                    if ui.button("‹ Back").clicked() {
                        state.open = false;
                    }
                    ui.strong("Static Mesh Editor");
                    ui.separator();
                    ui.label(&mesh.name);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Frame Mesh").clicked() {
                            state.camera = local_frame(mesh);
                        }
                        ui.checkbox(&mut state.grid, "Grid");
                        ui.checkbox(&mut state.collision, "Show Collision");
                    });
                });
            });
        SidePanel::right("mesh editor details")
            .frame(Frame::NONE.fill(STRIP).inner_margin(10))
            .resizable(true)
            .default_width(320.)
            .width_range(250. ..=460.)
            .show(ctx, |ui| {
                ui.heading("Mesh Details");
                ui.separator();
                ui.add_space(6.);
                ScrollArea::vertical().show(ui, |ui| {
                    CollapsingHeader::new("Mesh Statistics")
                        .default_open(true)
                        .show(ui, |ui| {
                            Grid::new("native-mesh-stats")
                                .spacing(vec2(16., 6.))
                                .show(ui, |ui| {
                                    for (label, value) in [
                                        ("Mesh", format!("{:?}", mesh.shape)),
                                        ("Draw vertices", format!("{vertices}")),
                                        ("Submitted triangles", format!("{}", vertices / 3)),
                                        ("Material slots", "1".into()),
                                        ("UV channels", "0".into()),
                                        ("Collision primitives", "1".into()),
                                    ] {
                                        ui.label(label);
                                        ui.monospace(value);
                                        ui.end_row();
                                    }
                                });
                            let (_, extents) = CollisionShape::bounds(mesh.shape, mesh.size.into());
                            let [x, y, z] = (2. * extents).to_array();
                            ui.weak(format!("Bounds: {x:.2} × {y:.2} × {z:.2} m"));
                        });
                    ui.separator();
                    CollapsingHeader::new("Material Slots")
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.label("Element 0");
                            if ui
                                .add_enabled(edit, Button::new("Open Material Graph"))
                                .clicked()
                            {
                                state.open = false;
                                *q = Some(Action::OpenMaterial);
                            }
                        });
                    ui.separator();
                    CollapsingHeader::new("Collision")
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.add_enabled_ui(edit, |ui| {
                                ComboBox::from_label("Collider")
                                    .selected_text(match mesh.collision_shape {
                                        CollisionShape::Automatic => "Automatic",
                                        CollisionShape::BoxBounds => "Box Bounds",
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut mesh.collision_shape,
                                            CollisionShape::Automatic,
                                            "Automatic",
                                        );
                                        ui.selectable_value(
                                            &mut mesh.collision_shape,
                                            CollisionShape::BoxBounds,
                                            "Box Bounds",
                                        );
                                    });
                                ui.weak(format!(
                                    "Runtime shape: {}",
                                    if mesh.fracture_mesh.is_some() && mesh.collision_shape == CollisionShape::Automatic { "Convex hull" } else { mesh.collision_shape.label(mesh.shape) }
                                ));
                                ui.add(Slider::new(&mut mesh.friction, 0. ..=1.).text("Friction"));
                                ui.add(
                                    Slider::new(&mut mesh.restitution, 0. ..=1.)
                                        .text("Restitution"),
                                );
                            });
                            ui.weak(if edit {
                                "Changes are saved on this actor and used next time you press Play."
                            } else {
                                "Stop live preview to change the collider."
                            });
                        });
                });
            });
        CentralPanel::default()
            .frame(Frame::NONE.fill(BLACK).inner_margin(4))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("mesh-projection")
                        .selected_text(state.camera.projection.label())
                        .show_ui(ui, |ui| {
                            for p in Projection::ALL {
                                ui.selectable_value(&mut state.camera.projection, p, p.label());
                            }
                        });
                    ComboBox::from_id_salt("mesh-preview-shading")
                        .selected_text(format!("{:?}", state.shading))
                        .show_ui(ui, |ui| {
                            for s in Shading::ALL {
                                ui.selectable_value(&mut state.shading, s, format!("{s:?}"));
                            }
                        });
                    ui.weak("Drag to orbit • Middle-drag to pan • Scroll to zoom");
                });
                ui.separator();
                let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
                if !rect.is_positive() {
                    return;
                }
                let (_, response) = ui.allocate_exact_size(rect.size(), Sense::drag());
                let delta = response.drag_delta();
                if response.dragged_by(PointerButton::Primary)
                    && state.camera.projection == Projection::Perspective
                {
                    state.camera.orbit(glam::Vec2::new(delta.x, delta.y));
                } else if response.dragged_by(PointerButton::Primary)
                    || response.dragged_by(PointerButton::Middle)
                {
                    state
                        .camera
                        .pan(glam::Vec2::new(delta.x, delta.y) / rect.width());
                }
                if response.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    state.camera.radius =
                        (state.camera.radius * (-scroll * 0.0025).exp()).clamp(0.4, 750.);
                }
                // Use fixed studio lighting, independent of the current level.
                let lighting = crate::stage::Lighting {
                    tone_mapping: crate::stage::ToneMap::Aces,
                    sky_brightness: 0.9,
                    sun_elevation: 48.,
                    ..Default::default()
                };
                let floor = Vec3::from(mesh.size).max_element().mul_add(12., 12.);
                let view = View {
                    weather_time: 0.,
                    cloud_advection: [0.; 2],
                    camera: state.camera,
                    grid: state.grid,
                    terrain_components: false,
                    shading: state.shading,
                    lighting,
                    show_post: false,
                    landscape: None,
                    items: vec![
                        Item {
                            model: Mat4::from_translation(Vec3::NEG_Y * 0.11)
                                * Mat4::from_scale(Vec3::new(floor, 0.2, floor)),
                            color: [124, 134, 149],
                            shape: Primitive::Box,
                            selected: false,
                            surface: None,
                            fracture_mesh: None,
                        },
                        Item {
                            model: Mat4::from_translation(preview_offset(mesh))
                                * Mat4::from_scale(mesh.size.into()),
                            color: mesh.color,
                            shape: mesh.shape,
                            selected: false,
                            surface: mesh.material_surface(),
                            fracture_mesh: mesh.fracture_mesh.clone(),
                        },
                    ],
                };
                let painter = ui.painter_at(rect);
                painter.add(PaintCallback {
                    rect,
                    callback: Arc::new(egui_glow::CallbackFn::new(move |info, p| {
                        let v = info.viewport_in_pixels();
                        unsafe {
                            renderer.paint_inspector(
                                p.gl(),
                                &view,
                                [v.left_px, v.from_bottom_px, v.width_px, v.height_px],
                                p.intermediate_fbo(),
                            );
                        }
                    })),
                });
                if state.collision {
                    let vp = state.camera.vp(rect.aspect_ratio());
                    let screen = |point: Vec3| {
                        let q = vp * (point + preview_offset(mesh)).extend(1.);
                        (q.w > 0.0 && q.is_finite()).then(|| {
                            rect.center()
                                + vec2(q.x * rect.width(), -q.y * rect.height()) * (0.5 / q.w)
                        })
                    };
                    for [a, b] in collider_lines_for(mesh)
                    {
                        if let (Some(a), Some(b)) = (screen(a), screen(b)) {
                            painter.line_segment(
                                [a, b],
                                Stroke::new(1.4_f32, Color32::from_rgb(96, 244, 109)),
                            );
                        }
                    }
                }
            });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_overlay_centers_on_scaled_mirrored_octant() {
        let size = Vec3::new(8., 4., 2.);
        let edges = collider_lines(
            Primitive::SphereOctantMirrored,
            CollisionShape::BoxBounds,
            size,
        );
        assert_eq!(edges.len(), 12);
        let (min, max) = edges.into_iter().flatten().fold(
            (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
            |(min, max), p| (min.min(p), max.max(p)),
        );
        assert_eq!(min, Vec3::new(-2.5, -0.75, -0.375));
        assert_eq!(max, Vec3::new(1.5, 1.25, 0.625));
        assert_eq!(
            collider_lines(Primitive::Sphere, CollisionShape::Automatic, Vec3::ONE).len(),
            192
        );
    }
}

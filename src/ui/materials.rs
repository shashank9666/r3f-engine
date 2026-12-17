use super::*;
use crate::{
    camera::Camera,
    material::{Graph, Kind, Node, Pin},
    render::{Item, View},
};
use glam::{Mat4, Vec3};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Workspace {
    draft: Option<Draft>,
}

struct Draft {
    index: usize,
    source: Object,
    graph: Graph,
    camera: Camera,
    box_preview: bool,
    active: Option<u32>,
    pan: Vec2,
    message: String,
}

impl Editor {
    pub(crate) fn open_material(&mut self) {
        if self.sim.is_some() {
            return;
        }
        let Some(index) = self.doc.selected else {
            return;
        };
        let Some(source) = self.doc.scene.objects.get(index).filter(|o| o.volume.is_none()).cloned() else {
            return;
        };
        self.workspace.mesh_inspector.open = false;
        let graph = source
            .material
            .clone()
            .unwrap_or_else(|| Graph::new(source.color));
        self.workspace.material_editor.draft = Some(Draft {
            index,
            source,
            graph,
            camera: Camera {
                focus: Vec3::new(0., 0.58, 0.),
                radius: 2.8,
                pitch: 0.27,
                ..Default::default()
            },
            box_preview: false,
            active: None,
            pan: Vec2::ZERO,
            message: String::new(),
        });
    }

    fn commit_material(&mut self, index: usize, material: Option<Graph>) {
        self.doc.scene.objects[index].material = material;
        self.fresh_key_edit();
    }

    #[cfg(feature = "capture")]
    pub(crate) fn capture_material_fixture(&mut self) {
        let mut source = Object::new(Primitive::Sphere, 1, Vec3::new(0., 0.52, 0.));
        source.name = "Blue Enamel".into();
        source.color = [28, 128, 228];
        self.doc.scene.objects = vec![source];
        self.doc.selected = Some(0);
        self.open_material();
        let mut graph = self
            .workspace
            .material_editor
            .draft
            .as_ref()
            .unwrap()
            .graph
            .clone();
        let metal = graph
            .add(Node::Scalar { value: 0.42 }, [35., 245.])
            .unwrap();
        graph.link(Some(metal), Pin::Surface(1)).unwrap();
        self.commit_material(0, Some(graph.clone()));
        let reopened =
            crate::scene::Scene::parse(&serde_json::to_string(&self.doc.scene).unwrap()).unwrap();
        assert_eq!(reopened.objects[0].material, Some(graph));
        assert!((reopened.objects[0].material_surface().unwrap().metallic - 0.42).abs() < 1e-6);
        self.open_material();
    }

    pub(super) fn material_window(&mut self, ctx: &Context) {
        let Some(mut draft) = self.workspace.material_editor.draft.take() else {
            return;
        };
        if self.sim.is_some() {
            return;
        }
        let mut open = true;
        let mut change = None;
        let mut revert = false;
        let editable = self.doc.selected == Some(draft.index)
            && self.doc.scene.objects.get(draft.index) == Some(&draft.source);
        Window::new(format!("{}   /   Material Graph", draft.source.name))
            .id(Id::new("r3f-material-editor"))
            .default_size(vec2(1040., 570.))
            .min_size(vec2(740., 440.))
            .resizable(true)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(editable, Button::new("Apply to Actor").fill(ACTIVE)).clicked() {
                        match draft.graph.surface(draft.source.color) {
                            Ok(_) => change = Some(draft.graph.clone()),
                            Err(e) => draft.message = e.into(),
                        }
                    }
                    if ui.add_enabled(editable && draft.source.material.is_some(), Button::new("Remove from Actor")).clicked() {
                        revert = true;
                    }
                    if ui.button("Reset Draft").clicked() {
                        draft.graph = draft.source.material.clone().unwrap_or_else(|| Graph::new(draft.source.color));
                        draft.active = None;
                        draft.message.clear();
                    }
                    if ui.button("Frame Graph").clicked() { draft.pan = Vec2::ZERO; }
                    ui.separator();
                    ui.weak("Click an output, then an input. Right-click an input to disconnect.");
                });
                if !editable { ui.colored_label(GOLD, "Actor changed or selection moved. Reopen its Material Graph to apply edits."); }
                ui.separator();
                let half = ui.available_width() * 0.36;
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(vec2(half, ui.available_height()), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(half);
                        ui.horizontal(|ui| {
                            ui.strong("Preview");
                            ui.selectable_value(&mut draft.box_preview, false, "Sphere");
                            ui.selectable_value(&mut draft.box_preview, true, "Cube");
                        });
                        preview(ui, &mut draft, self.renderer.clone(), half);
                        ui.add_space(7.);
                        ui.strong("Surface");
                        if let Ok(surface) = draft.graph.surface(draft.source.color) {
                            Grid::new("material-params").show(ui, |ui| {
                                ui.label("Roughness"); ui.monospace(format!("{:.2}", surface.roughness)); ui.end_row();
                                ui.label("Metallic"); ui.monospace(format!("{:.2}", surface.metallic)); ui.end_row();
                                ui.label("Emission"); ui.monospace(format!("{:.2}, {:.2}, {:.2}", surface.emission[0], surface.emission[1], surface.emission[2])); ui.end_row();
                            });
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (label, node) in [
                                ("+ Color", Node::Color { rgb: [255; 3] }),
                                ("+ Scalar", Node::Scalar { value: 0.5 }),
                                ("+ Tint", Node::Tint { color: None, strength: None }),
                                ("+ Multiply", Node::Multiply { a: None, b: None }),
                            ] {
                                if ui.button(label).clicked() {
                                    let pos = vec2(55. + 21. * (draft.graph.nodes.len() % 4) as f32, 225. + 27. * (draft.graph.nodes.len() % 5) as f32) - draft.pan;
                                    if draft.graph.add(node, [pos.x, pos.y]).is_none() { draft.message = "Graph node limit reached.".into(); }
                                }
                            }
                        });
                        if !draft.message.is_empty() { ui.colored_label(GOLD, &draft.message); }
                        canvas(ui, &mut draft);
                    });
                });
            });
        if editable && (change.is_some() || revert) {
            self.commit_material(draft.index, if revert { None } else { change });
            draft.source = self.doc.scene.objects[draft.index].clone();
            draft.message = if revert {
                "Reverted to the actor's default material.".into()
            } else {
                "Applied to actor.".into()
            };
        }
        if open {
            self.workspace.material_editor.draft = Some(draft);
        }
    }
}

fn preview(ui: &mut Ui, draft: &mut Draft, renderer: Arc<crate::render::Renderer>, width: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, width.min(330.)), Sense::drag());
    if response.dragged() {
        let d = ui.input(|i| i.pointer.delta());
        draft.camera.orbit(glam::Vec2::new(d.x, d.y));
    }
    if response.hovered() {
        draft.camera.radius = (draft.camera.radius
            * (-ui.input(|i| i.smooth_scroll_delta.y) * 0.002).exp())
        .clamp(1.4, 8.);
    }
    let surface = draft.graph.surface(draft.source.color).ok();
    let view = View {
        weather_time: 0.,
        cloud_advection: [0.; 2],
        camera: draft.camera,
        items: vec![
            Item {
                model: Mat4::from_translation(Vec3::new(0., 0.52, 0.)),
                color: draft.source.color,
                fracture_mesh: None,
                shape: if draft.box_preview {
                    Primitive::Box
                } else {
                    Primitive::Sphere
                },
                selected: false,
                surface,
            },
            Item {
                model: Mat4::from_scale_rotation_translation(
                    Vec3::new(5.4, 0.08, 5.4),
                    glam::Quat::IDENTITY,
                    Vec3::new(0., -0.04, 0.),
                ),
                color: [91, 102, 120],
                shape: Primitive::Box,
                selected: false,
                surface: None,
                fracture_mesh: None,
            },
        ],
        grid: false,
        terrain_components: false,
        shading: Shading::Lit,
        lighting: crate::stage::Lighting {
            sun_strength: 3.,
            sky_brightness: 0.9,
            cloud_cover: 0.18,
            ..Default::default()
        },
        show_post: false,
        landscape: None,
    };
    ui.painter_at(rect).add(PaintCallback {
        rect,
        callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
            let v = info.viewport_in_pixels();
            unsafe {
                renderer.paint_inspector(
                    painter.gl(),
                    &view,
                    [v.left_px, v.from_bottom_px, v.width_px, v.height_px],
                    painter.intermediate_fbo(),
                );
            }
        })),
    });
}

const BODY: f32 = 153.;
const ROW: f32 = 22.;
const TITLE_H: f32 = 24.;

fn pin_color(kind: Kind) -> Color32 {
    match kind {
        Kind::Color => Color32::from_rgb(214, 171, 44),
        Kind::Scalar => GREEN,
    }
}
fn pin_y(index: usize) -> f32 {
    TITLE_H + (index as f32 + 0.5) * ROW
}
fn label(ui: &Ui, at: Pos2, text: &str, align: Align2, c: Color32) {
    ui.painter()
        .text(at, align, text, FontId::proportional(13.), c);
}
fn title(ui: &Ui, origin: Pos2, name: &str, height: f32, active: bool) {
    let body = Rect::from_min_size(origin, vec2(BODY, height));
    ui.painter().rect_filled(body, 4, PANEL);
    ui.painter().rect_stroke(
        body,
        4,
        Stroke::new(1_f32, if active { BLUE } else { FIELD }),
        StrokeKind::Inside,
    );
    ui.painter().rect_filled(
        Rect::from_min_size(origin, vec2(BODY, TITLE_H)),
        4,
        if active { SELECT } else { FIELD },
    );
    label(
        ui,
        origin + vec2(8., TITLE_H * 0.5),
        name,
        Align2::LEFT_CENTER,
        TEXT,
    );
}
fn draw_wire(ui: &Ui, a: Pos2, b: Pos2, kind: Kind) {
    let reach = ((b.x - a.x).abs() * 0.45).clamp(20., 125.);
    ui.painter()
        .add(eframe::egui::epaint::CubicBezierShape::from_points_stroke(
            [a, a + vec2(reach, 0.), b - vec2(reach, 0.), b],
            false,
            Color32::TRANSPARENT,
            Stroke::new(1.7_f32, pin_color(kind)),
        ));
}
fn pin(ui: &mut Ui, at: Pos2, id: Id, kind: Kind, active: bool) -> Response {
    let response = ui.interact(
        Rect::from_center_size(at, vec2(17., 17.)),
        id,
        Sense::click(),
    );
    let r = if active || response.hovered() { 6. } else { 4. };
    ui.painter().circle_filled(at, r, pin_color(kind));
    response
}

fn canvas(ui: &mut Ui, d: &mut Draft) {
    let size = vec2(ui.available_width(), ui.available_height().max(340.));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let mut canvas = ui.new_child(UiBuilder::new().max_rect(rect));
    canvas.set_clip_rect(rect);
    let ui = &mut canvas;
    if response.dragged_by(PointerButton::Middle) {
        d.pan += ui.input(|i| i.pointer.delta());
    }
    let origin = rect.min + d.pan;
    let surface_origin = pos2(rect.right() - BODY - 32., rect.top() + 74.) + d.pan;
    ui.painter().rect_filled(rect, 0, BLACK);
    let step = 24.;
    for x in 0..=(rect.width() / step) as i32 {
        let px = rect.left() + (d.pan.x.rem_euclid(step)) + x as f32 * step;
        ui.painter()
            .vline(px, rect.y_range(), Stroke::new(1_f32, STRIP));
    }
    for y in 0..=(rect.height() / step) as i32 {
        let py = rect.top() + (d.pan.y.rem_euclid(step)) + y as f32 * step;
        ui.painter()
            .hline(rect.x_range(), py, Stroke::new(1_f32, STRIP));
    }
    let start = |id| {
        d.graph
            .nodes
            .iter()
            .find(|e| e.id == id)
            .map(|e| origin + vec2(e.position[0] + BODY, e.position[1] + pin_y(0)))
    };
    for e in &d.graph.nodes {
        for (i, link) in e.node.inputs().into_iter().enumerate() {
            if let Some((kind, Some(from))) = link {
                if let Some(a) = start(from) {
                    draw_wire(
                        ui,
                        a,
                        origin + vec2(e.position[0], e.position[1] + pin_y(i)),
                        kind,
                    );
                }
            }
        }
    }
    for (i, link) in d.graph.output.iter().enumerate() {
        if let Some(a) = link.and_then(start) {
            draw_wire(
                ui,
                a,
                surface_origin + vec2(0., pin_y(i)),
                Graph::surface_kind(i),
            );
        }
    }
    if let Some(id) = d.active {
        if let Some(e) = d.graph.nodes.iter().find(|e| e.id == id) {
            if let (Some(a), Some(b)) = (start(id), ui.ctx().pointer_hover_pos()) {
                if rect.contains(b) {
                    draw_wire(ui, a, b, e.node.kind());
                }
            }
        }
    }
    let mut delete = None;
    let mut link = None;
    for e in &mut d.graph.nodes {
        let id = ui.id().with(("material-node", e.id));
        let at = origin + vec2(e.position[0], e.position[1]);
        let name = match e.node {
            Node::Color { .. } => "Color",
            Node::Scalar { .. } => "Scalar",
            Node::Tint { .. } => "Tint",
            Node::Multiply { .. } => "Multiply",
        };
        let value = matches!(e.node, Node::Color { .. } | Node::Scalar { .. });
        title(
            ui,
            at,
            name,
            TITLE_H + (if value { 1. } else { 2. }) * ROW + 5.,
            d.active == Some(e.id),
        );
        let head = ui.interact(
            Rect::from_min_size(at, vec2(BODY - 23., TITLE_H)),
            id,
            Sense::drag(),
        );
        if head.dragged() {
            let delta = ui.input(|i| i.pointer.delta());
            e.position[0] = (e.position[0] + delta.x).clamp(-4000., 4000.);
            e.position[1] = (e.position[1] + delta.y).clamp(-4000., 4000.);
        }
        let close = ui.interact(
            Rect::from_min_size(at + vec2(BODY - 23., 0.), vec2(23., TITLE_H)),
            id.with("delete"),
            Sense::click(),
        );
        label(
            ui,
            close.rect.center(),
            "×",
            Align2::CENTER_CENTER,
            if close.hovered() { TEXT } else { MUTED },
        );
        if close.clicked() {
            delete = Some(e.id);
        }
        let out = at + vec2(BODY, pin_y(0));
        if pin(
            ui,
            out,
            id.with("output"),
            e.node.kind(),
            d.active == Some(e.id),
        )
        .clicked()
        {
            d.active = if d.active == Some(e.id) {
                None
            } else {
                Some(e.id)
            };
            d.message.clear();
        }
        if value {
            let mut field = ui.new_child(UiBuilder::new().id_salt(id.with("value")).max_rect(
                Rect::from_min_size(at + vec2(12., TITLE_H + 3.), vec2(BODY - 29., ROW)),
            ));
            field.set_clip_rect(rect);
            match &mut e.node {
                Node::Color { rgb } => {
                    field.color_edit_button_srgb(rgb);
                }
                Node::Scalar { value } => {
                    field.add(DragValue::new(value).range(0. ..=16.).speed(0.01));
                }
                _ => unreachable!(),
            }
        }
        for (i, input) in e.node.inputs().into_iter().enumerate() {
            if let Some((kind, connected)) = input {
                let point = at + vec2(0., pin_y(i));
                let label_name = match (e.node, i) {
                    (Node::Tint { .. }, 0) => "Color",
                    (Node::Tint { .. }, _) => "Strength",
                    (_, 0) => "A",
                    (_, _) => "B",
                };
                label(
                    ui,
                    point + vec2(11., 0.),
                    label_name,
                    Align2::LEFT_CENTER,
                    MUTED,
                );
                let response = pin(ui, point, id.with(i), kind, connected.is_some());
                if response.clicked() && d.active.is_some() {
                    link = Some((d.active, Pin::Node(e.id, i)));
                }
                if response.secondary_clicked() {
                    link = Some((None, Pin::Node(e.id, i)));
                }
            }
        }
    }
    title(
        ui,
        surface_origin,
        "Surface Output",
        TITLE_H + ROW * 5. + 6.,
        false,
    );
    for (i, name) in [
        "Base Color",
        "Metallic",
        "Roughness",
        "Emissive Color",
        "Emissive Strength",
    ]
    .into_iter()
    .enumerate()
    {
        let at = surface_origin + vec2(0., pin_y(i));
        label(ui, at + vec2(11., 0.), name, Align2::LEFT_CENTER, TEXT);
        let response = pin(
            ui,
            at,
            ui.id().with(("surface-input", i)),
            Graph::surface_kind(i),
            d.graph.output[i].is_some(),
        );
        if response.clicked() && d.active.is_some() {
            link = Some((d.active, Pin::Surface(i)));
        }
        if response.secondary_clicked() {
            link = Some((None, Pin::Surface(i)));
        }
    }
    if let Some((source, target)) = link {
        match d.graph.link(source, target) {
            Ok(()) => {
                d.active = None;
                d.message.clear();
            }
            Err(message) => d.message = message.into(),
        }
    }
    if let Some(id) = delete {
        d.graph.remove(id);
        if d.active == Some(id) {
            d.active = None;
        }
    }
}

use super::*;
use crate::blueprint::{Graph, Kind, Op};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Level,
    Class(u32),
}
#[derive(Clone, Copy)]
enum New {
    Actor,
    Mode,
    Convert(usize),
}

#[derive(Default)]
pub(crate) struct Workspace {
    focus: Option<Focus>,
    draft: Option<New>,
    name: String,
    node: Option<u32>,
    from: Option<u32>,
    pan: Vec2,
    status: String,
}
impl Workspace {
    pub(crate) fn close(&mut self) {
        self.focus = None;
    }
    fn open(&mut self, focus: Focus) {
        self.focus = Some(focus);
        self.node = None;
        self.from = None;
        self.pan = Vec2::ZERO;
        self.status.clear();
    }
    fn new_class(&mut self, request: New) {
        self.draft = Some(request);
        self.status.clear();
        self.name = match request {
            New::Actor => "NewActor".into(),
            New::Mode => "NewGameMode".into(),
            New::Convert(_) => "ActorBlueprint".into(),
        }
    }
}

impl Editor {
    #[cfg(feature = "capture")]
    pub(crate) fn capture_blueprint_graph(&mut self) {
        let library = &mut self.doc.scene.blueprints;
        let graph = &mut library.level;
        let a = graph.add(Op::SetGravity { y: -3.5 }, [260., 50.]);
        let b = graph.add(
            Op::Print {
                text: "Low gravity enabled".into(),
            },
            [500., 50.],
        );
        graph.connect(1, a).unwrap();
        graph.connect(a, b).unwrap();
        self.workspace.blueprints.open(Focus::Level);
        self.workspace.blueprints.node = Some(a);
    }

    pub(super) fn blueprint_toolbar(&mut self, ui: &mut Ui) {
        let response = control(ui, Icon::Graph, "", 34., TEXT, PANEL).on_hover_text("Blueprints");
        glyph(
            ui.painter(),
            response.rect.right_center() - vec2(1., 0.),
            Icon::Down,
            MUTED,
        );
        popup(ui, response, |ui| {
            ui.set_min_width(264.);
            let can_edit = self.sim.is_none();
            let ws = &mut self.workspace.blueprints;
            let data = &mut self.doc.scene.blueprints;
            let selected = self.doc.selected.filter(|i| {
                self.doc
                    .scene
                    .objects
                    .get(*i)
                    .is_some_and(|o| o.blueprint.is_none() && o.volume.is_none())
            });
            let mut close = false;
            section(ui, "BLUEPRINT CLASS");
            if ui
                .add_enabled(can_edit, Button::new("New Empty Blueprint Class..."))
                .clicked()
            {
                ws.new_class(New::Actor);
                close = true;
            }
            if ui
                .add_enabled(
                    can_edit && selected.is_some(),
                    Button::new("Convert Selection to Blueprint Class..."),
                )
                .clicked()
            {
                let i = selected.unwrap();
                ws.new_class(New::Convert(i));
                ws.name = format!("BP_{}", self.doc.scene.objects[i].name)
                    .chars()
                    .take(64)
                    .collect();
                close = true;
            }
            ui.menu_button("Open Blueprint Class", |ui| {
                if data.classes.is_empty() {
                    ui.weak("No Blueprint classes yet.");
                }
                for c in &data.classes {
                    if ui.button(c.name.as_str()).clicked() {
                        ws.open(Focus::Class(c.id));
                        self.workspace.mesh_inspector = Default::default();
                        close = true;
                    }
                }
            });
            section(ui, "LEVEL BLUEPRINTS");
            if ui.button("Open Level Blueprint").clicked() {
                ws.open(Focus::Level);
                self.workspace.mesh_inspector = Default::default();
                close = true;
            }
            section(ui, "PROJECT SETTINGS");
            let name = data
                .project_mode
                .and_then(|id| data.class(id))
                .map_or_else(|| "GameModeBase".to_owned(), |c| c.name.clone());
            ui.add_enabled_ui(can_edit, |ui| {
                ui.menu_button(format!("GameMode: {name}"), |ui| {
                    if ui
                        .selectable_value(&mut data.project_mode, None, "GameModeBase")
                        .clicked()
                    {
                        close = true;
                    }
                    for c in data.classes.iter().filter(|c| c.kind == Kind::GameMode) {
                        if ui
                            .selectable_value(&mut data.project_mode, Some(c.id), &c.name)
                            .clicked()
                        {
                            close = true;
                        }
                    }
                    if ui.button("New GameMode Blueprint...").clicked() {
                        ws.new_class(New::Mode);
                        close = true;
                    }
                })
            });
            section(ui, "WORLD OVERRIDE");
            let name = data
                .world_mode
                .and_then(|id| data.class(id))
                .map_or_else(|| "Not overridden".to_owned(), |c| c.name.clone());
            ui.add_enabled_ui(can_edit, |ui| {
                ui.menu_button(format!("GameMode: {name}"), |ui| {
                    if ui
                        .selectable_value(&mut data.world_mode, None, "Inherit Project Default")
                        .clicked()
                    {
                        close = true;
                    }
                    for c in data.classes.iter().filter(|c| c.kind == Kind::GameMode) {
                        if ui
                            .selectable_value(&mut data.world_mode, Some(c.id), &c.name)
                            .clicked()
                        {
                            close = true;
                        }
                    }
                })
            });
            if close {
                ui.memory_mut(|m| m.close_popup());
            }
        });
    }

    pub(super) fn blueprint_dialog(&mut self, ctx: &Context) {
        let ws = &mut self.workspace.blueprints;
        let Some(request) = ws.draft else {
            return;
        };
        let mut show = true;
        Window::new(match request {
            New::Actor => "New Empty Blueprint Class",
            New::Mode => "New GameMode Blueprint",
            New::Convert(_) => "Convert Selection to Blueprint Class",
        })
        .id(Id::new("create-blueprint-class"))
        .open(&mut show)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_min_width(310.);
            ui.label("Class name");
            ui.add(
                TextEdit::singleline(&mut ws.name)
                    .char_limit(64)
                    .desired_width(300.),
            );
            if !ws.status.is_empty() {
                ui.colored_label(GOLD, ws.status.as_str());
            }
            ui.horizontal(|ui| {
                let create = ui.add_enabled(self.sim.is_none(), Button::new("Create").fill(ACTIVE));
                if create.clicked() {
                    let template = match request {
                        New::Convert(i) => self
                            .doc
                            .scene
                            .objects
                            .get(i)
                            .filter(|o| {
                                Some(i) == self.doc.selected
                                    && o.blueprint.is_none()
                                    && o.volume.is_none()
                            })
                            .cloned(),
                        _ => None,
                    };
                    if matches!(request, New::Convert(_)) && template.is_none() {
                        ws.status = "The original selection has changed.".into();
                        return;
                    }
                    let kind = if matches!(request, New::Mode) {
                        Kind::GameMode
                    } else {
                        Kind::Actor
                    };
                    match self.doc.scene.blueprints.create(&ws.name, kind, template) {
                        Ok(id) => {
                            if let New::Convert(i) = request {
                                self.doc.scene.objects[i].blueprint = Some(id);
                            }
                            ws.draft = None;
                            ws.open(Focus::Class(id));
                            self.workspace.mesh_inspector = Default::default();
                        }
                        Err(err) => ws.status = err,
                    }
                }
                if ui.button("Cancel").clicked() {
                    ws.draft = None;
                }
            });
        });
        if !show {
            ws.draft = None;
        }
    }

    pub(super) fn blueprint_editor(&mut self, ui: &mut Ui, action: &mut Option<Action>) -> bool {
        let ws = &mut self.workspace.blueprints;
        let Some(focus) = ws.focus else {
            return false;
        };
        // Graph focus must not route Delete to the selected scene actor.
        if matches!(
            *action,
            Some(
                Action::Delete
                    | Action::DeleteDopeKeys
                    | Action::Duplicate
                    | Action::Focus
                    | Action::KeyTransform
                    | Action::Home
            )
        ) {
            *action = None;
        }
        let playing = self.sim.is_some();
        let selection = self.doc.selected;
        let scene = &mut self.doc.scene;
        let (title, kind, template, graph) = match focus {
            Focus::Level => (
                format!("{} > Level Blueprint", scene.name),
                None,
                None,
                &mut scene.blueprints.level,
            ),
            Focus::Class(id) => {
                let Some(c) = scene.blueprints.classes.iter_mut().find(|c| c.id == id) else {
                    ws.close();
                    return false;
                };
                (
                    c.name.clone(),
                    Some(c.kind),
                    c.template.as_ref().cloned(),
                    &mut c.graph,
                )
            }
        };

        let mut attach = false;
        let mut place = false;
        let row = strip(ui, 35., PANEL);
        let mut top = local(ui, row.shrink2(vec2(8., 2.)));
        top.strong(title);
        top.separator();
        top.weak("Event Graph");
        top.separator();
        if top.button("Home").clicked() {
            ws.pan = Vec2::ZERO;
        }
        if let Focus::Class(_) = focus {
            if kind == Some(Kind::Actor) {
                attach = top
                    .add_enabled(
                        !playing
                            && selection.is_some_and(|i| {
                                scene.objects.get(i).is_some_and(|o| o.volume.is_none())
                            }),
                        Button::new("Attach to Selection"),
                    )
                    .clicked();
                place = top.add_enabled(!playing && template.is_some() && scene.objects.len() < LIMIT, Button::new("Place Instance"))
                    .on_disabled_hover_text("Convert an existing actor to create reusable mesh and physics defaults. Empty classes attach to actors.").clicked();
            }
        }
        top.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, Icon::Close, "Close Blueprint editor", TEXT) {
                ws.close();
            }
            if playing {
                ui.colored_label(GREEN, "Playing (read only)");
            }
        });

        Frame::NONE.fill(STRIP).inner_margin(7).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.weak("ADD NODE");
                let mut to_add = None;
                for (label, op) in [
                    (
                        "Print",
                        Op::Print {
                            text: "Hello from Blueprint".into(),
                        },
                    ),
                    ("Set Gravity", Op::SetGravity { y: -9.81 }),
                    ("Impulse", Op::Impulse { xyz: [1., 0., 0.] }),
                    ("Begin Overlap", Op::BeginOverlap),
                    ("End Overlap", Op::EndOverlap),
                ] {
                    let supported = (kind == Some(Kind::Actor) || !op.actor_only())
                        && (!op.event() || !graph.nodes.iter().any(|n| n.op == op));
                    if ui
                        .add_enabled(!playing && supported, Button::new(label))
                        .clicked()
                    {
                        to_add = Some(op);
                    }
                }
                if let Some(op) = to_add {
                    let count = graph.nodes.len().saturating_sub(2);
                    let at = [
                        267. + 228. * ((count / 4) % 5) as f32 - ws.pan.x,
                        45. + 107. * (count % 4) as f32 - ws.pan.y,
                    ];
                    ws.node = Some(graph.add(op, at.map(|v| v.clamp(-10000., 10000.))));
                }
                ui.separator();
                ui.weak("Click an output pin, then an input pin. Middle-drag to pan.");
            });
        });
        let bounds = ui.available_rect_before_wrap();
        if bounds.width() > 250. && bounds.height() > 100. {
            let inspector_w = (bounds.width() * 0.28).clamp(185., 270.);
            let canvas = Rect::from_min_max(
                bounds.min,
                pos2(bounds.right() - inspector_w - 3., bounds.bottom()),
            );
            graph_canvas(ui, canvas, graph, ws, playing);
            let inspector = Rect::from_min_max(pos2(canvas.right() + 3., bounds.top()), bounds.max);
            let mut pane = ui.new_child(
                UiBuilder::new()
                    .max_rect(inspector)
                    .layout(Layout::top_down(Align::Min)),
            );
            pane.set_clip_rect(inspector);
            Frame::NONE
                .fill(PANEL)
                .inner_margin(9)
                .show(&mut pane, |ui| {
                    ui.set_width((inspector.width() - 18.).max(0.));
                    section(ui, "DETAILS");
                    if let Some(node) = ws
                        .node
                        .and_then(|id| graph.nodes.iter_mut().find(|n| n.id == id))
                    {
                        ui.strong(node.op.label());
                        ui.add_enabled_ui(!playing, |ui| match &mut node.op {
                            Op::Print { text } => {
                                ui.label("Message");
                                ui.add(
                                    TextEdit::singleline(text)
                                        .char_limit(160)
                                        .desired_width(ui.available_width()),
                                );
                            }
                            Op::SetGravity { y } => {
                                ui.add(
                                    DragValue::new(y)
                                        .speed(0.1)
                                        .range(-50. ..=50.)
                                        .suffix(" m/s² on Y"),
                                );
                            }
                            Op::Impulse { xyz } => {
                                ui.weak("Affects only a dynamic Self actor.");
                                for (a, v) in ["X", "Y", "Z"].into_iter().zip(xyz.iter_mut()) {
                                    ui.horizontal(|ui| {
                                        ui.label(a);
                                        ui.add(DragValue::new(v).speed(0.1).range(-1000. ..=1000.));
                                    });
                                }
                            }
                            _ => {
                                ui.weak("Connect the Exec output to an action.");
                            }
                        });
                        let id = node.id;
                        let removable = !node.op.protected_event();
                        if ui
                            .add_enabled(!playing, Button::new("Disconnect Exec Pins"))
                            .clicked()
                        {
                            graph.links.retain(|l| l.from != id && l.to != id);
                            ws.from = None;
                        }
                        if ui
                            .add_enabled(!playing && removable, Button::new("Delete Node"))
                            .clicked()
                        {
                            graph.remove(id);
                            ws.node = None;
                            ws.from = None;
                        }
                    } else {
                        ui.weak("Select a node to edit its properties.");
                    }
                    if let Some(from) = ws.from {
                        ui.separator();
                        ui.colored_label(BLUE, format!("Wiring output #{from}"));
                        if ui.button("Cancel Link").clicked() {
                            ws.from = None;
                        }
                    }
                    if !ws.status.is_empty() {
                        ui.colored_label(GOLD, ws.status.as_str());
                    }
                });
            ui.advance_cursor_after_rect(bounds);
        }
        if let Focus::Class(id) = focus {
            if attach {
                if let Some(i) = selection.filter(|&i| scene.objects[i].volume.is_none()) {
                    scene.objects[i].blueprint = Some(id);
                }
                ws.status = "Blueprint attached to the selected actor.".into();
            }
            if place {
                if let Some(mut object) = template {
                    object.blueprint = Some(id);
                    object.fracture_bond = None;
                    object.position = (self.camera.focus + Vec3::Y * 1.5)
                        .clamp(Vec3::splat(-1000.), Vec3::splat(1000.))
                        .to_array();
                    scene.objects.push(object);
                    self.doc.selected = Some(scene.objects.len() - 1);
                    ws.close();
                }
            }
        }
        true
    }
}

fn section(ui: &mut Ui, text: &str) {
    ui.add_space(4.);
    ui.label(RichText::new(text).small().strong().color(MUTED));
    ui.separator();
}

fn graph_canvas(ui: &mut Ui, rect: Rect, graph: &mut Graph, ws: &mut Workspace, playing: bool) {
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 3, Color32::from_gray(24));
    let pan_id = ui.id().with("blueprint-canvas");
    let background = ui.interact(rect, pan_id, Sense::click_and_drag());
    if background.dragged_by(PointerButton::Middle) {
        ws.pan =
            (ws.pan + background.drag_delta()).clamp(Vec2::splat(-10000.), Vec2::splat(10000.));
    }
    if background.clicked() {
        ws.node = None;
        ws.from = None;
    }
    for (spacing, color) in [
        (24., Color32::from_gray(33)),
        (120., Color32::from_gray(43)),
    ] {
        let mut x = rect.left() + ws.pan.x.rem_euclid(spacing);
        let mut y = rect.top() + ws.pan.y.rem_euclid(spacing);
        while x < rect.right() {
            painter.vline(x, rect.y_range(), Stroke::new(1_f32, color));
            x += spacing;
        }
        while y < rect.bottom() {
            painter.hline(rect.x_range(), y, Stroke::new(1_f32, color));
            y += spacing;
        }
    }
    let cards =
        |at: [f32; 2]| Rect::from_min_size(rect.min + ws.pan + vec2(at[0], at[1]), vec2(196., 72.));
    let pin = |card: Rect, output| {
        pos2(
            if output {
                card.right() - 10.
            } else {
                card.left() + 10.
            },
            card.top() + 50.,
        )
    };
    let wire = |a: Pos2, b: Pos2, color| {
        let n = ((b.x - a.x).abs() * 0.46).clamp(32., 180.);
        painter.add(eframe::egui::epaint::CubicBezierShape::from_points_stroke(
            [a, a + vec2(n, 0.), b - vec2(n, 0.), b],
            false,
            Color32::TRANSPARENT,
            Stroke::new(2_f32, color),
        ));
    };
    for link in &graph.links {
        if let (Some(a), Some(b)) = (
            graph.nodes.iter().find(|n| n.id == link.from),
            graph.nodes.iter().find(|n| n.id == link.to),
        ) {
            wire(pin(cards(a.at), true), pin(cards(b.at), false), TEXT);
        }
    }
    if let Some(from) = ws
        .from
        .and_then(|id| graph.nodes.iter().find(|n| n.id == id))
    {
        if let Some(mouse) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| rect.contains(*p))
        {
            wire(pin(cards(from.at), true), mouse, BLUE);
        }
    }
    let mut commit = None;
    for node in &mut graph.nodes {
        let card = cards(node.at);
        if !rect.intersects(card) {
            continue;
        }
        let head = Rect::from_min_size(card.min, vec2(card.width(), 31.));
        let card_hit = ui.interact(
            head.intersect(rect),
            pan_id.with((node.id, "node")),
            if playing {
                Sense::click()
            } else {
                Sense::click_and_drag()
            },
        );
        if card_hit.clicked() || card_hit.dragged() {
            ws.node = Some(node.id);
        }
        if card_hit.dragged() {
            node.at[0] = (node.at[0] + card_hit.drag_delta().x).clamp(-10000., 10000.);
            node.at[1] = (node.at[1] + card_hit.drag_delta().y).clamp(-10000., 10000.);
        }
        painter.rect_filled(card, 4, PANEL);
        painter.rect_filled(
            head,
            4,
            if node.op.event() {
                Color32::from_rgb(100, 42, 48)
            } else {
                Color32::from_rgb(38, 66, 99)
            },
        );
        painter.rect_stroke(
            card,
            4,
            Stroke::new(
                1_f32,
                if ws.node == Some(node.id) {
                    GOLD
                } else {
                    FIELD
                },
            ),
            StrokeKind::Inside,
        );
        painter.text(
            head.left_center() + vec2(8., 0.),
            Align2::LEFT_CENTER,
            node.op.label(),
            FontId::proportional(13.),
            TEXT,
        );
        for output in [false, true] {
            if !output && node.op.event() {
                continue;
            }
            let point = pin(card, output);
            let ink = if output && ws.from == Some(node.id) {
                BLUE
            } else {
                TEXT
            };
            let hit = ui.interact(
                Rect::from_center_size(point, vec2(20., 25.)).intersect(rect),
                pan_id.with((node.id, output)),
                Sense::click(),
            );
            painter.circle_filled(point, if hit.hovered() { 5. } else { 4. }, ink);
            painter.text(
                point + vec2(if output { -10. } else { 10. }, 0.),
                if output {
                    Align2::RIGHT_CENTER
                } else {
                    Align2::LEFT_CENTER
                },
                "Exec",
                FontId::proportional(11.),
                MUTED,
            );
            if hit.clicked() && !playing {
                if output {
                    ws.from = Some(node.id);
                } else if let Some(from) = ws.from.take() {
                    commit = Some((from, node.id));
                }
            }
        }
    }
    if let Some((from, to)) = commit {
        ws.status = match graph.connect(from, to) {
            Ok(()) => String::new(),
            Err(err) => err,
        };
    }
}

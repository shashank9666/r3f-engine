use crate::editor::{Action, Editor};
use crate::render::Shading;
use crate::scene::{Object, Shape, LIMIT};
use eframe::egui::{self, *};

pub const ACCENT: Color32 = Color32::from_rgb(86, 224, 185);
pub const INK: Color32 = Color32::from_rgb(14, 24, 29);
pub const MUTED: Color32 = Color32::from_rgb(151, 165, 183);
pub const TEXT: Color32 = Color32::from_rgb(228, 234, 241);
const BASE: Color32 = Color32::from_rgb(24, 28, 35);
const TOP: Color32 = Color32::from_rgb(18, 21, 27);
const FIELD: Color32 = Color32::from_rgb(37, 43, 52);
const LINE: Color32 = Color32::from_rgb(51, 58, 69);
pub const AXES: [Color32; 3] = [
    Color32::from_rgb(255, 105, 98),
    Color32::from_rgb(103, 221, 136),
    Color32::from_rgb(86, 164, 255),
];

pub fn theme(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    let mut v = Visuals::dark();
    v.panel_fill = BASE;
    v.window_fill = BASE;
    v.extreme_bg_color = TOP;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(33, 82, 79);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    for item in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        item.corner_radius = 5.into();
        item.bg_stroke = Stroke::NONE;
        item.weak_bg_fill = FIELD;
        item.bg_fill = FIELD;
    }
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 69, 83);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(46, 88, 83);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    style.visuals = v;
    style.spacing.item_spacing = vec2(6., 6.);
    style.spacing.interact_size = vec2(38., 26.);
    style.spacing.button_padding = vec2(9., 5.);
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(13.5));
    ctx.set_style(style);
}

fn bar(fill: Color32, x: i8, y: i8) -> Frame {
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(x, y))
        .stroke(Stroke::new(1.0_f32, LINE))
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).strong().color(MUTED));
}

fn button(
    ui: &mut Ui,
    label: &str,
    tooltip: &str,
    enabled: bool,
    action: Action,
    queued: &mut Option<Action>,
) {
    if ui
        .add_enabled(enabled, Button::new(label))
        .on_hover_text(tooltip)
        .clicked()
    {
        *queued = Some(action);
    }
}

fn brand(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(29., 30.), Sense::hover());
    let p = rect.center();
    let polygon = |points: &[(f32, f32)], color| {
        ui.painter().add(egui::Shape::convex_polygon(
            points.iter().map(|(x, y)| p + vec2(*x, *y)).collect(),
            color,
            Stroke::NONE,
        ))
    };
    polygon(&[(0., -14.), (13., -7.), (0., 0.), (-13., -7.)], ACCENT);
    polygon(
        &[(-13., -4.), (-1.5, 2.), (-1.5, 14.), (-13., 7.5)],
        Color32::from_rgb(36, 143, 125),
    );
    polygon(
        &[(13., -4.), (1.5, 2.), (1.5, 14.), (13., 7.5)],
        Color32::from_rgb(52, 192, 163),
    );
    ui.label(RichText::new("R3F").strong().size(18.));
    ui.label(RichText::new("ENGINE").size(14.).color(MUTED));
}

fn transform(
    ui: &mut Ui,
    name: &str,
    values: &mut [f32; 3],
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
) {
    ui.label(name);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        let width = (ui.available_width() - 56.) / 3.;
        for (axis, value) in values.iter_mut().enumerate() {
            ui.label(
                RichText::new(["X", "Y", "Z"][axis])
                    .color(AXES[axis])
                    .size(12.),
            );
            ui.add_sized(
                [width, 26.],
                DragValue::new(value)
                    .fixed_decimals(2)
                    .range(range.clone())
                    .speed(speed),
            );
        }
    });
}
fn split(ui: &mut Ui, text: &str) {
    ui.add_space(6.);
    ui.separator();
    ui.add_space(5.);
    heading(ui, text);
    ui.add_space(3.);
}
fn properties(ui: &mut Ui, obj: &mut Object) {
    ui.add(
        TextEdit::singleline(&mut obj.name)
            .char_limit(64)
            .desired_width(f32::INFINITY)
            .margin(vec2(8., 6.)),
    );
    split(ui, "TRANSFORM");
    transform(ui, "Position", &mut obj.position, -1000.0..=1000.0, 0.025);
    transform(ui, "Rotation (°)", &mut obj.rotation, -360.0..=360.0, 0.5);
    if obj.shape == Shape::Sphere {
        ui.label("Diameter");
        ui.add_sized(
            [ui.available_width(), 26.],
            DragValue::new(&mut obj.size[0])
                .fixed_decimals(2)
                .speed(0.025)
                .range(0.05..=100.),
        );
        obj.size = [obj.size[0]; 3];
    } else {
        transform(ui, "Size", &mut obj.size, 0.05..=100.0, 0.025);
    }
    split(ui, "MATERIAL");
    ui.horizontal(|ui| {
        ui.color_edit_button_srgb(&mut obj.color);
        let [r, g, b] = obj.color;
        ui.monospace(format!("#{r:02X}{g:02X}{b:02X}"));
    });
    ui.horizontal(|ui| {
        for color in [
            [255, 96, 39],
            [255, 178, 56],
            [224, 226, 213],
            [35, 167, 161],
            [72, 135, 234],
            [142, 103, 219],
            [63, 80, 102],
        ] {
            let [r, g, b] = color;
            let (rect, response) = ui.allocate_exact_size(vec2(24., 22.), Sense::click());
            ui.painter()
                .rect_filled(rect.shrink(2.), 4, Color32::from_rgb(r, g, b));
            if color == obj.color || response.hovered() {
                ui.painter()
                    .rect_stroke(rect, 5, Stroke::new(1.0_f32, TEXT), StrokeKind::Outside);
            }
            if response.clicked() {
                obj.color = color;
            }
        }
    });
    split(ui, "RIGID BODY");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut obj.dynamic, true, "Dynamic");
        ui.selectable_value(&mut obj.dynamic, false, "Fixed");
    });
    ui.spacing_mut().slider_width = ui.available_width() - 60.;
    ui.label("Friction");
    ui.add(Slider::new(&mut obj.friction, 0.0..=1.0).fixed_decimals(2));
    ui.label("Restitution");
    ui.add(Slider::new(&mut obj.restitution, 0.0..=1.0).fixed_decimals(2));
}

impl Editor {
    pub fn panels(&mut self, ctx: &Context, action: &mut Option<Action>) {
        use Action::*;
        if self.immersive {
            self.viewport_panel(ctx, action);
            return;
        }
        let editing = self.sim.is_none();
        let room = self.doc.scene.objects.len() < LIMIT;
        let width = ctx.screen_rect().width();
        TopBottomPanel::top("toolbar")
            .frame(bar(TOP, 14, 9))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.set_height(32.);
                    brand(ui);
                    ui.add_space(8.);
                    ui.separator();
                    ui.add_space(4.);
                    button(ui, "New", "New scene  ·  Ctrl+N", editing, New, action);
                    button(ui, "Open", "Open scene  ·  Ctrl+O", editing, Open, action);
                    button(
                        ui,
                        if self.dirty() { "Save *" } else { "Save" },
                        "Save scene  ·  Ctrl+S",
                        editing,
                        Save,
                        action,
                    );
                    button(
                        ui,
                        "Save as",
                        "Save a copy  ·  Ctrl+Shift+S",
                        editing,
                        SaveAs,
                        action,
                    );
                    ui.separator();
                    button(
                        ui,
                        "Undo",
                        "Ctrl+Z",
                        editing && self.can_undo(),
                        Undo,
                        action,
                    );
                    button(
                        ui,
                        "Redo",
                        "Ctrl+Y",
                        editing && self.can_redo(),
                        Redo,
                        action,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        button(
                            ui,
                            "Stop",
                            "Return to edit mode  ·  Esc",
                            !editing,
                            Stop,
                            action,
                        );
                        button(
                            ui,
                            "Step",
                            "Pause and advance one tick",
                            !editing,
                            Step,
                            action,
                        );
                        let title = match &self.sim {
                            None => "▶  Play",
                            Some(sim) if sim.paused => "▶  Resume",
                            _ => "Ⅱ  Pause",
                        };
                        if ui
                            .add(
                                Button::new(RichText::new(title).color(INK).strong())
                                    .fill(ACCENT)
                                    .min_size(vec2(88., 29.)),
                            )
                            .on_hover_text("Space")
                            .clicked()
                        {
                            *action = Some(Play);
                        }
                        if let Some(sim) = &self.sim {
                            ui.label(
                                RichText::new(format!("{:.2} s", sim.ticks as f32 / 60.))
                                    .color(ACCENT)
                                    .monospace(),
                            );
                        }
                    });
                });
            });
        TopBottomPanel::bottom("status").frame(bar(TOP,14,3)).show(ctx,|ui|{
            ui.horizontal(|ui|{
                let (rect,_)=ui.allocate_exact_size(vec2(9.,9.),Sense::hover());
                ui.painter().circle_filled(rect.center(),4.,ACCENT);
                let mode=match &self.sim { None=>"Edit", Some(sim) if sim.paused=>"Paused", _=>"Playing" };
                ui.strong(mode);
                ui.separator();
                ui.label(RichText::new("Drag to orbit     •     Middle drag to pan     •     Wheel to zoom     •     F to focus").size(12.5).color(MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    ui.label(RichText::new("Rapier   /   60 Hz").size(12.).color(MUTED));
                    if width>1160.{
                        ui.separator();
                        ui.label(RichText::new(if self.dirty(){"Unsaved changes"}else if self.path.is_some(){"Saved"}else{"Local scene"}).size(12.).color(MUTED)).on_hover_text(self.path.as_ref().map(|p|p.display().to_string()).unwrap_or_default());
                    }
                });
            });
        });
        SidePanel::left("hierarchy")
            .resizable(true)
            .default_width(222.)
            .width_range(198.0..=320.)
            .frame(bar(BASE, 12, 14))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    heading(ui, "HIERARCHY");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(self.doc.scene.objects.len().to_string()).color(MUTED),
                        );
                    });
                });
                ui.add_enabled(
                    editing,
                    TextEdit::singleline(&mut self.doc.scene.name)
                        .char_limit(64)
                        .font(FontId::proportional(17.))
                        .frame(false)
                        .desired_width(f32::INFINITY),
                );
                ui.horizontal(|ui| {
                    button(
                        ui,
                        "+  Box",
                        "Add a box",
                        editing && room,
                        Add(Shape::Box),
                        action,
                    );
                    button(
                        ui,
                        "+  Sphere",
                        "Add a sphere",
                        editing && room,
                        Add(Shape::Sphere),
                        action,
                    );
                });
                ui.separator();
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        for (i, obj) in self.doc.scene.objects.iter().enumerate() {
                            let selected = self.doc.selected == Some(i);
                            let (r, res) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 30.),
                                Sense::click(),
                            );
                            let p = ui.painter();
                            if selected || res.hovered() {
                                p.rect_filled(
                                    r,
                                    5,
                                    if selected {
                                        Color32::from_rgb(32, 67, 67)
                                    } else {
                                        FIELD
                                    },
                                );
                            }
                            let icon = r.left_center() + vec2(16., 0.);
                            let [red, g, b] = obj.color;
                            let color = Color32::from_rgb(red, g, b);
                            if obj.shape == Shape::Sphere {
                                p.circle_filled(icon, 6., color);
                            } else {
                                p.rect_filled(
                                    Rect::from_center_size(icon, Vec2::splat(11.)),
                                    2,
                                    color,
                                );
                            }
                            p.with_clip_rect(r.shrink2(vec2(24., 0.))).text(
                                icon + vec2(15., 0.),
                                Align2::LEFT_CENTER,
                                &obj.name,
                                FontId::proportional(14.),
                                if selected { ACCENT } else { TEXT },
                            );
                            if !obj.dynamic {
                                p.text(
                                    r.right_center() - vec2(7., 0.),
                                    Align2::RIGHT_CENTER,
                                    "F",
                                    FontId::monospace(11.),
                                    MUTED,
                                );
                            }
                            if res.clicked() {
                                self.doc.selected = Some(i);
                            }
                            if res.double_clicked() {
                                self.doc.selected = Some(i);
                                *action = Some(Focus);
                            }
                            res.on_hover_text(format!(
                                "{} · {:?} · {}",
                                obj.name,
                                obj.shape,
                                if obj.dynamic { "Dynamic" } else { "Fixed" }
                            ));
                        }
                    });
            });
        SidePanel::right("properties")
            .resizable(true)
            .default_width(268.)
            .width_range(244.0..=360.)
            .frame(bar(BASE, 15, 14))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    heading(ui, "INSPECTOR");
                    if let Some(i) = self.doc.selected {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{:?}", self.doc.scene.objects[i].shape))
                                    .size(12.)
                                    .color(ACCENT),
                            );
                        });
                    }
                });
                ui.add_space(5.);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if let Some(i) = self.doc.selected {
                            if !editing {
                                ui.label(RichText::new("Stop playback to edit").color(ACCENT));
                            }
                            ui.add_enabled_ui(editing, |ui| {
                                properties(ui, &mut self.doc.scene.objects[i]);
                                ui.add_space(6.);
                                ui.separator();
                                ui.horizontal(|ui| {
                                    button(ui, "Duplicate", "Ctrl+D", room, Duplicate, action);
                                    button(ui, "Delete", "Delete object", true, Delete, action);
                                });
                            });
                        } else {
                            ui.label(
                                RichText::new("Select an object in the viewport or hierarchy.")
                                    .color(MUTED),
                            );
                        }
                    });
            });
        self.viewport_panel(ctx, action);
    }

    fn viewport_panel(&mut self, ctx: &Context, action: &mut Option<Action>) {
        use Action::*;
        CentralPanel::default()
            .frame(Frame::NONE.fill(BASE))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(6.);
                    let wide = ui.available_width() > 620.;
                    let compact = ui.available_width() < 390.;
                    if wide {
                        ui.label(RichText::new("Perspective").color(TEXT));
                        ui.separator();
                    }
                    ComboBox::from_id_salt("shading")
                        .width(89.)
                        .selected_text(format!("{:?}", self.shading))
                        .show_ui(ui, |ui| {
                            for mode in Shading::ALL {
                                ui.selectable_value(&mut self.shading, mode, format!("{mode:?}"));
                            }
                        });
                    if self.sim.is_none() && !compact {
                        let snap = self
                            .snap
                            .map_or_else(|| "Snap off".to_owned(), |s| format!("Snap {s} m"));
                        ComboBox::from_id_salt("snap")
                            .width(110.)
                            .selected_text(snap)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.snap, None, "Snap off");
                                for size in [0.1, 0.25, 0.5, 1., 2., 5.] {
                                    ui.selectable_value(
                                        &mut self.snap,
                                        Some(size),
                                        format!("{size} m"),
                                    );
                                }
                            })
                            .response
                            .on_hover_text("Snap translation handles to the world grid");
                    }
                    if self.immersive {
                        let title = match &self.sim {
                            None => "Play",
                            Some(s) if s.paused => "Resume",
                            _ => "Pause",
                        };
                        button(ui, title, "Space", true, Play, action);
                        button(ui, "Stop", "Esc", self.sim.is_some(), Stop, action);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.);
                        let label = if self.immersive {
                            "Exit immersive"
                        } else if wide {
                            "Immersive"
                        } else {
                            "F11"
                        };
                        button(
                            ui,
                            label,
                            "Toggle immersive viewport  ·  F11",
                            true,
                            Immersive,
                            action,
                        );
                        if wide {
                            button(ui, "Home", "Reset camera  ·  Home", true, Home, action);
                            button(
                                ui,
                                "Focus",
                                "Frame selected  ·  F",
                                self.doc.selected.is_some(),
                                Focus,
                                action,
                            );
                        }
                        if !compact
                            && ui
                                .selectable_label(self.grid, "Grid")
                                .on_hover_text("Toggle grid  ·  G")
                                .clicked()
                        {
                            *action = Some(Grid);
                        }
                    });
                });
                self.viewport(ui);
            });
    }
}

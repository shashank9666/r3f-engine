mod bars;
mod dock;
mod icons;
mod trays;

use crate::{
    editor::{Action, Editor},
    render::Shading,
    scene::{Object, Shape as Primitive, LIMIT},
};
use eframe::egui::*;
use icons::{glyph, Icon};
use std::collections::{HashSet, VecDeque};

const BLACK: Color32 = Color32::from_gray(15);
const TITLE: Color32 = Color32::from_gray(21);
const PANEL: Color32 = Color32::from_gray(36);
const STRIP: Color32 = Color32::from_gray(29);
const FIELD: Color32 = Color32::from_gray(47);
const BUTTON: Color32 = Color32::from_gray(57);
const HOVER: Color32 = Color32::from_gray(72);
const TEXT: Color32 = Color32::from_gray(211);
const MUTED: Color32 = Color32::from_gray(158);
const BLUE: Color32 = Color32::from_rgb(43, 169, 229);
const SELECT: Color32 = Color32::from_rgb(57, 90, 121);
const ACTIVE: Color32 = Color32::from_rgb(0, 111, 208);
const GREEN: Color32 = Color32::from_rgb(137, 196, 62);
const GOLD: Color32 = Color32::from_rgb(255, 176, 20);
pub const AXES: [Color32; 3] = [
    Color32::from_rgb(224, 46, 37),
    Color32::from_rgb(132, 194, 41),
    Color32::from_rgb(40, 130, 232),
];

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Tool {
    Select,
    #[default]
    Move,
    Rotate,
    Scale,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tray {
    #[default]
    Closed,
    Content,
    Log,
    Diagnostics,
    Help,
}

pub struct Workspace {
    pub tool: Tool,
    pub hidden: HashSet<usize>,
    pub angle_snap: Option<f32>,
    pub scale_snap: Option<f32>,
    pub speed: f32,
    pub show_axes: bool,
    tray: Tray,
    log: VecDeque<String>,
    console: String,
    query: String,
    details_query: String,
    assets_query: String,
    layers: bool,
    world: bool,
    tree_collapsed: bool,
    filter: usize,
    category: usize,
    show_dock: bool,
    show_tree: bool,
    show_details: bool,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            tool: Tool::Move,
            hidden: HashSet::new(),
            angle_snap: Some(10.),
            scale_snap: Some(0.25),
            speed: 1.,
            show_axes: true,
            tray: Tray::Closed,
            log: VecDeque::from(["R3F Engine 0.2.0  |  Native OpenGL renderer ready".to_owned()]),
            console: String::new(),
            query: String::new(),
            details_query: String::new(),
            assets_query: String::new(),
            layers: false,
            world: false,
            tree_collapsed: false,
            filter: 0,
            category: 0,
            show_dock: true,
            show_tree: true,
            show_details: true,
        }
    }
}

impl Workspace {
    pub fn reset_scene(&mut self) {
        self.hidden.clear();
        self.query.clear();
        self.details_query.clear();
        self.filter = 0;
        self.category = 0;
        self.tree_collapsed = false;
    }
    pub fn log(&mut self, text: String) {
        if self.log.len() >= 150 {
            self.log.pop_front();
        }
        self.log.push_back(text);
    }
    pub fn object_removed(&mut self, index: usize) {
        self.hidden = self
            .hidden
            .iter()
            .copied()
            .filter(|&n| n != index)
            .map(|n| if n > index { n - 1 } else { n })
            .collect();
    }
    fn toggle(&mut self, t: Tray) {
        self.tray = if self.tray == t { Tray::Closed } else { t };
    }
    pub fn shortcuts(&mut self, ctx: &Context, queued: &mut Option<Action>) {
        ctx.input(|i| {
            if i.modifiers.command && i.key_pressed(Key::Space) {
                self.toggle(Tray::Content);
                return;
            }
            if !i.modifiers.is_none() {
                return;
            }
            if i.key_pressed(Key::Escape) && self.tray != Tray::Closed {
                self.tray = Tray::Closed;
                *queued = None;
            }
            if i.key_pressed(Key::F1) {
                self.toggle(Tray::Help);
            }
            for (key, tool) in [
                (Key::Q, Tool::Select),
                (Key::W, Tool::Move),
                (Key::E, Tool::Rotate),
                (Key::R, Tool::Scale),
            ] {
                if i.key_pressed(key) {
                    self.tool = tool;
                }
            }
        });
    }
}

pub fn theme(ctx: &Context) {
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut fonts = FontDefinitions::default();
        fonts
            .font_data
            .insert("Segoe UI".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "Segoe UI".into());
        ctx.set_fonts(fonts);
    }
    let mut style = (*ctx.style()).clone();
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = FIELD;
    v.extreme_bg_color = BLACK;
    v.window_stroke = Stroke::new(1_f32, BLACK);
    v.menu_corner_radius = 3.into();
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACTIVE;
    v.selection.stroke = Stroke::new(1_f32, BLUE);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, TITLE);
    for (w, bg) in [
        (&mut v.widgets.inactive, BUTTON),
        (&mut v.widgets.hovered, HOVER),
        (&mut v.widgets.active, ACTIVE),
        (&mut v.widgets.open, HOVER),
    ] {
        w.corner_radius = 3.into();
        w.bg_stroke = Stroke::NONE;
        w.weak_bg_fill = bg;
        w.bg_fill = bg;
        w.expansion = 0.;
    }
    style.visuals = v;
    style.spacing.item_spacing = vec2(3., 2.);
    style.spacing.interact_size = vec2(18., 19.);
    style.spacing.button_padding = vec2(5., 2.);
    style.spacing.menu_margin = Margin::same(4);
    style.spacing.scroll.bar_width = 6.;
    style.spacing.icon_width = 13.;
    style.spacing.icon_width_inner = 9.;
    for role in [TextStyle::Body, TextStyle::Button] {
        style.text_styles.insert(role, FontId::proportional(12.));
    }
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(11.));
    ctx.set_style(style);
}

fn label(p: &Painter, pos: Pos2, text: &str, size: f32, color: Color32) {
    p.text(
        pos,
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(size),
        color,
    );
}
fn local(ui: &mut Ui, r: Rect) -> Ui {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.set_clip_rect(r.intersect(ui.clip_rect()));
    child
}
fn strip(ui: &mut Ui, height: f32, color: Color32) -> Rect {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(r, 0, color);
    r
}
fn control(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    width: f32,
    color: Color32,
    fill: Color32,
) -> Response {
    let (r, res) =
        ui.allocate_exact_size(vec2(width, ui.spacing().interact_size.y), Sense::click());
    let p = ui.painter();
    let bg = if res.is_pointer_button_down_on() {
        SELECT
    } else if res.hovered() {
        HOVER
    } else {
        fill
    };
    p.rect_filled(r, 3, bg);
    let has_icon = icon != Icon::None;
    if has_icon {
        let center = if text.is_empty() {
            r.center()
        } else {
            r.left_center() + vec2(12., 0.)
        };
        glyph(p, center, icon, color);
    }
    if !text.is_empty() {
        let p = p.with_clip_rect(r);
        if has_icon {
            label(&p, r.left_center() + vec2(23., 0.), text, 12., TEXT);
        } else {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::proportional(12.),
                color,
            );
        }
    }
    res.on_hover_cursor(CursorIcon::PointingHand)
}
fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, color: Color32) -> bool {
    control(ui, icon, "", 22., color, Color32::TRANSPARENT)
        .on_hover_text(tip)
        .clicked()
}
fn popup(ui: &Ui, response: Response, contents: impl FnOnce(&mut Ui)) {
    let id = response.id.with("dropdown");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    popup_below_widget(
        ui,
        id,
        &response,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(138.);
            ui.spacing_mut().item_spacing.y = 1.;
            contents(ui);
        },
    );
}
fn item(ui: &mut Ui, queued: &mut Option<Action>, title: &str, action: Action, enabled: bool) {
    if ui
        .add_enabled(
            enabled,
            Button::new(title).frame(false).min_size(vec2(156., 21.)),
        )
        .clicked()
    {
        *queued = Some(action);
        ui.close_menu();
        ui.memory_mut(|m| m.close_popup());
    }
}
fn divide(ui: &mut Ui) {
    ui.add(Separator::default().vertical().spacing(8.));
}
fn search(ui: &mut Ui, query: &mut String, width: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(width.max(42.), 19.), Sense::hover());
    ui.painter().rect_filled(r, 9, BLACK);
    glyph(
        ui.painter(),
        r.left_center() + vec2(10., 0.),
        Icon::Search,
        MUTED,
    );
    let edit = Rect::from_min_max(r.min + vec2(20., 0.), r.max - vec2(19., 0.));
    local(ui, edit).add(
        TextEdit::singleline(query)
            .frame(false)
            .hint_text("Search...")
            .desired_width(edit.width())
            .margin(vec2(1., 1.)),
    );
    if !query.is_empty() {
        let mut right = local(
            ui,
            Rect::from_min_size(r.right_top() - vec2(19., 0.), vec2(19., 19.)),
        );
        if control(
            &mut right,
            Icon::Close,
            "",
            18.,
            MUTED,
            Color32::TRANSPARENT,
        )
        .clicked()
        {
            query.clear();
        }
    }
}

impl Editor {
    pub fn panels(&mut self, ctx: &Context, action: &mut Option<Action>) {
        self.window_chrome(ctx, action);
        if !self.immersive {
            self.footer(ctx, action);
            self.tray(ctx, action);
            if self.workspace.show_dock {
                self.dock(ctx, action);
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(BLACK).inner_margin(3))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                self.view_bar(ui, action);
                if self.timeline_open && !self.immersive {
                    self.timeline(ui, action);
                }
                self.viewport(ui);
            });
        bars::window_resize(ctx);
    }
}

impl Editor {
    fn timeline(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        use crate::stage::MAX_FRAME;
        let end = self.animation_end();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Animation").strong());
            ui.add_enabled_ui(self.sim.is_none(), |ui| {
                if ui
                    .button(if self.animation_playing {
                        "Pause"
                    } else {
                        "Play keys"
                    })
                    .clicked()
                {
                    if self.animation_playing {
                        self.animation_playing = false;
                    } else {
                        self.animation_preview = true;
                        if self.animation_frame >= end as f32 {
                            self.animation_frame = 0.;
                        }
                        self.animation_playing = true;
                    }
                }
                if ui.button("Edit pose").clicked() {
                    self.animation_preview = false;
                    self.animation_playing = false;
                }
                let mut frame = self.animation_frame.round().clamp(0., MAX_FRAME as f32) as u32;
                let shown_end = end.max(frame);
                if ui
                    .add(Slider::new(&mut frame, 0..=shown_end).text("Frame · 24 fps"))
                    .changed()
                {
                    self.animation_frame = frame as f32;
                    self.animation_preview = true;
                    self.animation_playing = false;
                }
                if ui
                    .add_enabled(
                        !self.animation_playing,
                        DragValue::new(&mut frame)
                            .range(0..=MAX_FRAME)
                            .prefix("Set "),
                    )
                    .changed()
                {
                    self.animation_frame = frame as f32;
                }
                if ui
                    .add_enabled(
                        self.doc.selected.is_some() && !self.animation_preview,
                        Button::new("Set key"),
                    )
                    .clicked()
                {
                    *action = Some(Action::KeyTransform);
                }
                if let Some(obj) = self.doc.selected.map(|i| &self.doc.scene.objects[i]) {
                    if ui
                        .add_enabled(
                            !self.animation_playing && obj.keys.iter().any(|k| k.frame == frame),
                            Button::new("Delete key"),
                        )
                        .clicked()
                    {
                        *action = Some(Action::DeleteKey);
                    }
                    ui.label(format!("{} keys", obj.keys.len()));
                }
            });
        });
    }
}

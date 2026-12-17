mod bars;
mod render_menu;
mod blueprints;
mod dock;
mod edit;
pub(crate) use edit::clipboard_action as edit_clipboard_action;
mod dope_sheet;
mod files;
mod fracture;
mod icons;
mod modes;
mod materials;
pub(crate) mod placement;
mod trays;
pub(crate) mod workspace_menus;
mod weather_panel;
mod static_mesh;

use crate::{
    editor::{Action, Editor},
    render::Shading,
    scene::{Object, Shape as Primitive, LIMIT},
};
use eframe::egui::*;
use icons::{glyph, Icon};
use std::collections::{HashSet, VecDeque};

// Neutral editor chrome keeps the scene as the visual focus. Blue is reserved
// for interactive focus, selected rows, and the active tool.
const BLACK: Color32 = Color32::from_gray(16);
const TITLE: Color32 = Color32::from_gray(21);
const PANEL: Color32 = Color32::from_gray(29);
const STRIP: Color32 = Color32::from_gray(36);
const FIELD: Color32 = Color32::from_gray(26);
const BUTTON: Color32 = Color32::from_gray(43);
const HOVER: Color32 = Color32::from_gray(58);
const BORDER: Color32 = Color32::from_gray(52);
const TEXT: Color32 = Color32::from_gray(224);
const MUTED: Color32 = Color32::from_gray(163);
const BLUE: Color32 = Color32::from_rgb(61, 158, 248);
const SELECT: Color32 = Color32::from_rgb(11, 78, 135);
const ACTIVE: Color32 = Color32::from_rgb(11, 91, 161);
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
    render_queue: render_menu::Queue,
    pub tool: Tool,
    pub(crate) edit: edit::Workspace,
    placement: bool,
    light_mixer: bool,
    weather_open: bool,
    camera_move: Option<placement::CameraMove>,
    pub(crate) mesh_inspector: static_mesh::MeshInspector,
    pub hidden: HashSet<usize>,
    actor_favorites: HashSet<usize>,
    actor_pins: HashSet<usize>,
    pub angle_snap: Option<f32>,
    pub scale_snap: Option<f32>,
    pub speed: f32,
    pub orbit_speed: f32,
    pub show_axes: bool,
    pub show_post: bool,
    pub show_view_toolbar: bool,
    pub game_view: bool,
    pub(crate) fracture: fracture::Workspace,
    pub(crate) blueprints: blueprints::Workspace,
    material_editor: materials::Workspace,
    tray: Tray,
    mode: modes::Mode,
    log: VecDeque<String>,
    console: String,
    query: String,
    details_query: String,
    assets_query: String,
    layers: bool,
    world: bool,
    post_tab: bool,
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
            render_queue: Default::default(),
            edit: Default::default(),
            placement: false,
            light_mixer: false,
            weather_open: false,
            camera_move: None,
            mesh_inspector: Default::default(),
            hidden: HashSet::new(),
            actor_favorites: HashSet::new(),
            actor_pins: HashSet::new(),
            angle_snap: Some(10.),
            scale_snap: Some(0.25),
            speed: 1.,
            orbit_speed: 1.,
            show_axes: true,
            show_post: true,
            show_view_toolbar: true,
            game_view: false,
            fracture: Default::default(),
            blueprints: Default::default(),
            material_editor: Default::default(),
            tray: Tray::Closed,
            mode: modes::Mode::Selection,
            log: VecDeque::from(["R3F Engine 0.2.0  |  Native OpenGL renderer ready".to_owned()]),
            console: String::new(),
            query: String::new(),
            details_query: String::new(),
            assets_query: String::new(),
            layers: false,
            world: false,
            post_tab: false,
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
    #[cfg(feature = "capture")]
    pub(crate) fn capture_post_tab(&mut self) {
        self.post_tab = true;
        self.world = false;
        self.show_dock = true;
        self.show_details = true;
    }

    pub fn reset_scene(&mut self) {
        self.material_editor = Default::default();
        self.edit = Default::default();
        self.mode = modes::Mode::Selection;
        self.fracture = Default::default();
        self.blueprints = Default::default();
        self.game_view = false;
        self.camera_move = None;
        self.hidden.clear();
        self.clear_outliner_marks();
        self.mesh_inspector = Default::default();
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
    pub fn clear_outliner_marks(&mut self) {
        self.actor_favorites.clear();
        self.actor_pins.clear();
    }
    pub fn object_removed(&mut self, index: usize) {
        fn remap(indices: &mut HashSet<usize>, removed: usize) {
            *indices = indices.iter().copied()
                .filter(|&n| n != removed)
                .map(|n| if n > removed { n - 1 } else { n })
                .collect();
        }
        remap(&mut self.hidden, index);
        remap(&mut self.actor_favorites, index);
        remap(&mut self.actor_pins, index);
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
    v.window_fill = PANEL;
    v.faint_bg_color = STRIP;
    v.extreme_bg_color = FIELD;
    v.code_bg_color = BLACK;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.menu_corner_radius = 4.into();
    v.selection.bg_fill = SELECT;
    v.selection.stroke = Stroke::new(1.0_f32, BLUE);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke.color = TEXT;
    for (w, bg, outline) in [
        (&mut v.widgets.inactive, BUTTON, BORDER),
        (&mut v.widgets.hovered, HOVER, HOVER),
        (&mut v.widgets.active, ACTIVE, BLUE),
        (&mut v.widgets.open, HOVER, BLUE),
    ] {
        w.corner_radius = 3.into();
        w.fg_stroke.color = TEXT;
        w.bg_stroke = Stroke::new(1.0_f32, outline);
        w.weak_bg_fill = bg;
        w.bg_fill = bg;
        w.expansion = 0.;
    }
    style.visuals = v;
    style.spacing.item_spacing = vec2(3., 2.);
    style.spacing.interact_size = vec2(18., 19.);
    style.spacing.button_padding = vec2(5., 2.);
    style.spacing.menu_margin = Margin::same(7);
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
    item_with_hint(ui, queued, title, action, enabled, "");
}

fn item_with_hint(
    ui: &mut Ui, queued: &mut Option<Action>, title: &str, action: Action, enabled: bool, disabled_reason: &str,
) {
    let response = ui.add_enabled(enabled, Button::new(title).frame(false).min_size(vec2(156., 21.)));
    let response = if !enabled && !disabled_reason.is_empty() {
        response.on_disabled_hover_text(disabled_reason)
    } else {
        response
    };
    if response.clicked() {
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
    #[cfg(feature="capture")]
    pub(crate) fn capture_weather_panel(&mut self, open: bool) { self.workspace.weather_open=open; }

    pub fn panels(&mut self, ctx: &Context, action: &mut Option<Action>) {
        self.render_queue_tick(ctx);
        self.window_chrome(ctx, action);
        self.edit_dialog(ctx, action);
        self.blueprint_dialog(ctx);
        self.material_window(ctx);
        if !self.immersive {
            self.placement_windows(ctx, action);
            self.mixer_window(ctx);
            self.weather_window(ctx);
        }
        if self.mesh_inspector_panel(ctx, action) {
            bars::window_resize(ctx);
            return;
        }
        if !self.immersive {
            self.footer(ctx, action);
            self.tray(ctx, action);
            if self.workspace.show_dock {
                self.dock(ctx, action);
            }
            self.mode_panel(ctx, action);
            if self.timeline_open {
                TopBottomPanel::bottom("sequencer-dock")
                    .frame(
                        Frame::NONE
                            .fill(STRIP)
                            .inner_margin(Margin::symmetric(10, 7)),
                    )
                    .resizable(true)
                    .default_height(245.)
                    .height_range(120.0..=(ctx.screen_rect().height() * 0.55).max(120.))
                    .show(ctx, |ui| {
                        ScrollArea::vertical()
                            .id_salt("sequencer-dock-scroll")
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                self.dope_sheet(ui, action);
                            });
                    });
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(BLACK).inner_margin(3))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                if self.blueprint_editor(ui, action) {
                    return;
                }
                if self.workspace.show_view_toolbar {
                    self.view_bar(ui, action);
                }
                self.viewport(ui);
            });
        bars::window_resize(ctx);
    }
}

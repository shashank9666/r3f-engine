use super::*;

fn toggle_max(ctx: &Context) {
    ctx.send_viewport_cmd(ViewportCommand::Maximized(
        !ctx.input(|i| i.viewport().maximized.unwrap_or(false)),
    ));
}

pub(super) fn window_resize(ctx: &Context) {
    use ResizeDirection::*;
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.pointer_hover_pos() else {
        return;
    };
    let r = ctx.screen_rect();
    let side = |v: f32, max: f32| {
        if v < 4. {
            -1
        } else if v > max - 4. {
            1
        } else {
            0
        }
    };
    let (dir, cursor) = match (side(pos.x, r.width()), side(pos.y, r.height())) {
        (-1, 0) => (West, CursorIcon::ResizeHorizontal),
        (1, 0) => (East, CursorIcon::ResizeHorizontal),
        (0, -1) => (North, CursorIcon::ResizeVertical),
        (0, 1) => (South, CursorIcon::ResizeVertical),
        (-1, -1) => (NorthWest, CursorIcon::ResizeNwSe),
        (1, 1) => (SouthEast, CursorIcon::ResizeNwSe),
        (-1, 1) => (SouthWest, CursorIcon::ResizeNeSw),
        (1, -1) => (NorthEast, CursorIcon::ResizeNeSw),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

fn drag(ui: &Ui, r: Rect, id: &str) {
    let res = ui.interact(r, ui.id().with(id), Sense::click_and_drag());
    if res.double_clicked() {
        toggle_max(ui.ctx());
    } else if res.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

fn dropdown(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    width: f32,
    col: Color32,
    bg: Color32,
) -> Response {
    let res = control(ui, icon, text, width, col, bg);
    glyph(
        ui.painter(),
        res.rect.right_center() - vec2(8., 0.),
        Icon::Down,
        MUTED,
    );
    res
}

fn snap(ui: &mut Ui, icon: Icon, step: &mut Option<f32>, choices: &[f32], unit: &str, tip: &str) {
    let key = step.map_or_else(|| "Off".into(), |s| format!("{s}{unit}"));
    let res = dropdown(
        ui,
        icon,
        &key,
        if unit == " m" { 79. } else { 64. },
        if step.is_some() { BLUE } else { MUTED },
        PANEL,
    )
    .on_hover_text(tip);
    popup(ui, res, |ui| {
        if ui.selectable_value(step, None, "Off").clicked() {
            ui.memory_mut(|m| m.close_popup());
        }
        for &s in choices {
            if ui
                .selectable_value(step, Some(s), format!("{s}{unit}"))
                .clicked()
            {
                ui.memory_mut(|m| m.close_popup());
            }
        }
    });
}

impl Editor {
    pub(super) fn add_menu(&self, ui: &mut Ui, queue: &mut Option<Action>) {
        self.placement_menu(ui, queue, true);
    }

    fn menu(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        use Action::*;
        let edit = self.sim.is_none();
        let picked = self.doc.selected.is_some();
        menu::bar(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 10.;
            ui.menu_button("File", |ui| {
                item(ui, q, "New Level       Ctrl+N", New, edit);
                item(ui, q, "Open Level     Ctrl+O", Open, edit);
                item(ui, q, "Open Drop Yard", Sample, edit);
                item(ui, q, "Open Motion Lab", MotionLab, edit);
                item(ui, q, "Open Landscape Lab", LandscapeLab, edit);
                item(ui, q, "Open Animation Lab", AnimationLab, edit);
                ui.separator();
                item(ui, q, "Save Level      Ctrl+S", Save, edit);
                item(ui, q, "Save Level As...", SaveAs, edit);
                ui.separator();
                if ui.button("Exit").clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                    ui.close_menu();
                }
            });
            ui.menu_button("Edit", |ui| {
                item(ui, q, "Undo     Ctrl+Z", Undo, edit && self.can_undo());
                item(ui, q, "Redo     Ctrl+Y", Redo, edit && self.can_redo());
                ui.separator();
                item(
                    ui,
                    q,
                    "Duplicate     Ctrl+D",
                    Duplicate,
                    edit && picked && self.doc.scene.objects.len() < LIMIT,
                );
                item(ui, q, "Delete           Del", Delete, edit && picked);
            });
            ui.menu_button("Window", |ui| {
                if ui.add_enabled(self.doc.selected.is_some_and(|i| self.doc.scene.objects[i].volume.is_none()) && self.sim.is_none(), Button::new("Material Graph…")).clicked() {
                    *q = Some(Action::OpenMaterial);
                    ui.close_menu();
                }
                ui.checkbox(&mut self.workspace.show_dock, "Right dock");
                if ui
                    .checkbox(&mut self.workspace.show_tree, "Outliner")
                    .changed()
                {
                    self.workspace.show_dock = true;
                }
                if ui
                    .checkbox(&mut self.workspace.show_details, "Details")
                    .changed()
                {
                    self.workspace.show_dock = true;
                }
                if ui
                    .selectable_label(
                        self.workspace.show_dock
                            && self.workspace.show_details
                            && self.workspace.post_tab,
                        "Post Processing",
                    )
                    .clicked()
                {
                    self.workspace.show_dock = true;
                    self.workspace.show_details = true;
                    self.workspace.world = false;
                    self.workspace.post_tab = true;
                    ui.close_menu();
                }
                for (t, name) in [
                    (Tray::Content, "Content Drawer"),
                    (Tray::Log, "Output Log"),
                    (Tray::Diagnostics, "Diagnostics"),
                ] {
                    if ui
                        .selectable_label(self.workspace.tray == t, name)
                        .clicked()
                    {
                        self.workspace.toggle(t);
                        ui.close_menu();
                    }
                }
                ui.checkbox(&mut self.timeline_open, "Sequencer");
                if ui
                    .selectable_label(
                        self.workspace.show_view_toolbar,
                        "Show Viewport Toolbar    Ctrl+Shift+T",
                    )
                    .clicked()
                {
                    *q = Some(ViewToolbar);
                }
                if ui
                    .selectable_label(self.workspace.game_view, "Game View")
                    .clicked()
                {
                    *q = Some(GameView);
                }
                item(ui, q, "Immersive     F11", Immersive, true);
            });
            ui.menu_button("Tools", |ui| {
                self.add_menu(ui, q);
                if ui.button("Landscape & Foliage").clicked() {
                    self.set_editor_mode(modes::Mode::Landscape);
                    ui.close_menu();
                }
                ui.checkbox(&mut self.timeline_open, "Animation Dope Sheet");
                item(
                    ui,
                    q,
                    "Add Practice Rig",
                    AddPracticeRig,
                    edit && self.doc.scene.rig.is_none(),
                );
                let box_selected = self
                    .doc
                    .selected
                    .is_some_and(|i| self.doc.scene.objects[i].shape == crate::scene::Shape::Box);
                ui.menu_button("Modeling", |ui| {
                    for (axis, name) in ["X", "Y", "Z"].into_iter().enumerate() {
                        item(
                            ui,
                            q,
                            &format!("Split box on local {name}"),
                            SplitBox(axis),
                            edit && box_selected,
                        );
                        item(
                            ui,
                            q,
                            &format!("Mirror duplicate across world {name} = 0"),
                            MirrorObject(axis),
                            edit && picked,
                        );
                    }
                });
                let sphere_selected = self
                    .doc
                    .selected
                    .is_some_and(|i| self.doc.scene.objects[i].shape == Primitive::Sphere);
                ui.menu_button("Fracture", |ui| {
                    item(
                        ui,
                        q,
                        "Fracture into 8 physics pieces",
                        Fracture([2; 3]),
                        edit && (box_selected || sphere_selected),
                    );
                    item(
                        ui,
                        q,
                        "Box grid: 12 physics pieces",
                        Fracture([3, 2, 2]),
                        edit && box_selected,
                    );
                });
                ui.separator();
                for (name, tool) in [
                    ("Select   Q", Tool::Select),
                    ("Move    W", Tool::Move),
                    ("Rotate   E", Tool::Rotate),
                    ("Scale     R", Tool::Scale),
                ] {
                    if ui
                        .selectable_value(&mut self.workspace.tool, tool, name)
                        .clicked()
                    {
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Build", |ui| {
                if ui.button("Validate Level").clicked() {
                    self.workspace.log(
                        self.doc
                            .scene
                            .validate()
                            .map_or_else(|e| e, |_| "Level validation passed".to_owned()),
                    );
                    self.workspace.tray = Tray::Log;
                    ui.close_menu();
                }
                item(ui, q, "Run simulation", Play, edit);
            });
            ui.menu_button("Platforms", |ui| {
                ui.label("Windows 64-bit");
                item(ui, q, "Save JSON for Web Preview", SaveAs, edit);
            });
            ui.menu_button("Select", |ui| {
                if ui.button("Deselect All").clicked() {
                    self.doc.selected = None;
                    ui.close_menu();
                }
                if ui.button("Show All Actors").clicked() {
                    self.workspace.hidden.clear();
                    ui.close_menu();
                }
                item(ui, q, "Frame Selected    F", Focus, picked);
            });
            ui.menu_button("Actor", |ui| {
                self.add_menu(ui, q);
                item(
                    ui,
                    q,
                    "Duplicate",
                    Duplicate,
                    edit && picked && self.doc.scene.objects.len() < LIMIT,
                );
                item(ui, q, "Delete", Delete, edit && picked);
                if ui
                    .add_enabled(picked, Button::new("Hide Selected"))
                    .clicked()
                {
                    if let Some(n) = self.doc.selected {
                        self.workspace.hidden.insert(n);
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Keyboard Shortcuts    F1").clicked() {
                    self.workspace.toggle(Tray::Help);
                    ui.close_menu();
                }
                ui.label(format!("R3F Engine  {}", env!("CARGO_PKG_VERSION")));
            });
        });
    }

    pub(super) fn window_chrome(&mut self, ctx: &Context, q: &mut Option<Action>) {
        let immersive = self.immersive;
        TopBottomPanel::top("titlebar")
            .frame(Frame::NONE.fill(TITLE))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let h = if immersive { 24. } else { 46. };
                let title = strip(ui, h, TITLE);
                let c = title.left_center() + vec2(23., 0.);
                let p = ui.painter();
                if !immersive {
                    p.circle_stroke(c, 17., Stroke::new(1.4_f32, MUTED));
                    p.circle_stroke(c, 14.5, Stroke::new(0.65_f32, HOVER));
                }
                if immersive {
                    glyph(p, c, Icon::Box, TEXT);
                } else {
                    for (points, color) in [
                        ([(0., -11.), (10., -5.5), (0., 0.), (-10., -5.5)], TEXT),
                        ([(-10., -4.), (-1., 1.5), (-1., 11.), (-10., 5.5)], MUTED),
                        (
                            [(10., -4.), (1., 1.5), (1., 11.), (10., 5.5)],
                            Color32::from_gray(99),
                        ),
                    ] {
                        p.add(Shape::convex_polygon(
                            points.map(|(x, y)| c + vec2(x, y)).to_vec(),
                            color,
                            Stroke::NONE,
                        ));
                    }
                }
                let mut menus = local(
                    ui,
                    Rect::from_min_size(title.min + vec2(50., 1.), vec2(548., 20.)),
                );
                self.menu(&mut menus, q);
                let mut right = local(
                    ui,
                    Rect::from_min_size(title.right_top() - vec2(105., 0.), vec2(105., 21.)),
                );
                right.spacing_mut().item_spacing.x = 0.;
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                for (ico, tip) in [
                    (Icon::Min, "Minimize"),
                    (
                        if maximized { Icon::Restore } else { Icon::Max },
                        "Maximize / Restore",
                    ),
                    (Icon::Close, "Close"),
                ] {
                    if control(&mut right, ico, "", 35., MUTED, TITLE)
                        .on_hover_text(tip)
                        .clicked()
                    {
                        match ico {
                            Icon::Min => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                            Icon::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                            _ => toggle_max(ctx),
                        }
                    }
                }
                label(
                    ui.painter(),
                    title.right_top() + vec2(-208., 11.),
                    "R3F Engine",
                    12.,
                    TEXT,
                );
                drag(
                    ui,
                    Rect::from_min_max(
                        title.min + vec2(598., 0.),
                        title.right_top() + vec2(-106., 22.),
                    ),
                    "title_drag",
                );
                if !immersive {
                    let tab = Rect::from_min_size(title.min + vec2(81., 21.), vec2(175., 25.));
                    ui.painter().rect_filled(tab, 3, PANEL);
                    glyph(
                        ui.painter(),
                        tab.left_center() + vec2(14., 0.),
                        Icon::World,
                        GOLD,
                    );
                    let name = format!(
                        "{}{}",
                        self.doc.scene.name,
                        if self.dirty() { "*" } else { "" }
                    );
                    label(
                        &ui.painter_at(tab),
                        tab.left_center() + vec2(28., 0.),
                        &name,
                        12.,
                        TEXT,
                    );
                    let mut home = local(
                        ui,
                        Rect::from_min_size(title.min + vec2(54., 22.), vec2(26., 23.)),
                    );
                    if icon_button(&mut home, Icon::Home, "Reset camera  ·  Home", MUTED) {
                        *q = Some(Action::Home);
                    }
                    drag(
                        ui,
                        Rect::from_min_max(tab.right_top(), title.max),
                        "tab_drag",
                    );
                    let r = strip(ui, 34., PANEL);
                    let mut toolbar = local(ui, r.shrink2(vec2(8., 3.)));
                    toolbar.spacing_mut().interact_size.y = 24.;
                    toolbar.spacing_mut().item_spacing.x = 8.;
                    self.toolbar(&mut toolbar, q);
                }
            });
    }

    fn toolbar(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        use Action::*;
        let edit = self.sim.is_none();
        if icon_button(
            ui,
            Icon::Save,
            "Save Level  ·  Ctrl+S",
            if edit { TEXT } else { MUTED },
        ) && edit
        {
            *q = Some(Save);
        }
        if icon_button(ui, Icon::Browse, "Content Drawer  ·  Ctrl+Space", MUTED) {
            self.workspace.toggle(Tray::Content);
        }
        divide(ui);
        let mode = self.editor_mode();
        let res = dropdown(ui, mode.icon(), mode.label(), 148., TEXT, BLACK);
        popup(ui, res, |ui| {
            for next in modes::Mode::ALL {
                if ui.selectable_label(mode == next, next.label()).clicked() {
                    self.set_editor_mode(next);
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
        if control(
            ui,
            Icon::Graph,
            "",
            29.,
            TEXT,
            if self.timeline_open { ACTIVE } else { PANEL },
        )
        .on_hover_text("Toggle Sequencer")
        .clicked()
        {
            self.timeline_open = !self.timeline_open;
        }
        divide(ui);
        let add =
            control(ui, Icon::Add, "", 34., TEXT, PANEL).on_hover_text("Quickly add an actor");
        glyph(
            ui.painter(),
            add.rect.right_center() - vec2(1., 0.),
            Icon::Down,
            MUTED,
        );
        popup(ui, add, |ui| self.add_menu(ui, q));
        self.blueprint_toolbar(ui);
        let tree =
            control(ui, Icon::Tree, "", 34., TEXT, PANEL).on_hover_text("Outliner and layers");
        glyph(
            ui.painter(),
            tree.rect.right_center() - vec2(1., 0.),
            Icon::Down,
            MUTED,
        );
        popup(ui, tree, |ui| {
            for (layers, title) in [(false, "Outliner"), (true, "Layers")] {
                if ui
                    .selectable_value(&mut self.workspace.layers, layers, title)
                    .clicked()
                {
                    self.workspace.show_tree = true;
                    self.workspace.show_dock = true;
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
        for (ico, tip, enabled, a) in [
            (Icon::Undo, "Undo  ·  Ctrl+Z", edit && self.can_undo(), Undo),
            (Icon::Redo, "Redo  ·  Ctrl+Y", edit && self.can_redo(), Redo),
        ] {
            if icon_button(
                ui,
                ico,
                tip,
                if enabled {
                    TEXT
                } else {
                    MUTED.gamma_multiply(0.55)
                },
            ) && enabled
            {
                *q = Some(a);
            }
        }
        let settings = control(ui, Icon::More, "", 19., TEXT, PANEL);
        popup(ui, settings, |ui| {
            if ui.button("World Settings").clicked() {
                self.workspace.world = true;
                self.workspace.post_tab = false;
                self.workspace.show_details = true;
                self.workspace.show_dock = true;
                ui.memory_mut(|m| m.close_popup());
            }
            item(ui, q, "Open Level", Open, edit);
            item(ui, q, "Save Level As...", SaveAs, edit);
        });
        divide(ui);
        self.play_group(ui, q);
    }

    fn play_group(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        use Action::*;
        let paused = self.sim.as_ref().is_some_and(|s| s.paused);
        let playing = self.sim.is_some();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            let dim = Color32::from_gray(100);
            for (ico, tip, enabled, tint, command) in [
                (
                    Icon::Play,
                    "Play or resume  ·  Space",
                    !playing || paused,
                    GREEN,
                    Play,
                ),
                (
                    Icon::Pause,
                    "Pause  ·  Space",
                    playing && !paused,
                    GOLD,
                    Play,
                ),
                (Icon::Stop, "Stop  ·  Esc", playing, AXES[0], Stop),
                (Icon::Step, "Advance one frame", playing, TEXT, Step),
            ] {
                if control(ui, ico, "", 24., if enabled { tint } else { dim }, BUTTON)
                    .on_hover_text(tip)
                    .clicked()
                    && enabled
                {
                    *q = Some(command);
                }
            }
            let res = control(ui, Icon::More, "", 18., TEXT, BUTTON);
            popup(ui, res, |ui| {
                item(ui, q, "Immersive viewport", Immersive, true);
                if ui.button("Simulation diagnostics").clicked() {
                    self.workspace.tray = Tray::Diagnostics;
                    self.immersive = false;
                    ui.memory_mut(|m| m.close_popup());
                }
            });
        });
        if let Some(s) = &self.sim {
            ui.label(RichText::new(format!("  {:.2} s", s.ticks as f32 / 60.)).color(GREEN));
        }
    }

    pub(super) fn view_bar(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        let r = strip(ui, 25., PANEL);
        let mut row = local(ui, r.shrink2(vec2(4., 1.)));
        let ui = &mut row;
        ui.spacing_mut().interact_size.y = 21.;
        ui.spacing_mut().item_spacing.x = 2.;
        let wide = r.width() > 855.;
        let medium = r.width() > 715.;
        if self.immersive {
            self.play_group(ui, q);
            divide(ui);
        }
        for (tool, icon, tip) in [
            (Tool::Select, Icon::Select, "Select  ·  Q"),
            (Tool::Move, Icon::Move, "Translate  ·  W"),
            (Tool::Rotate, Icon::Rotate, "Rotate  ·  E"),
            (Tool::Scale, Icon::Scale, "Scale  ·  R"),
        ] {
            if icon_button(
                ui,
                icon,
                tip,
                if self.workspace.tool == tool {
                    BLUE
                } else {
                    TEXT
                },
            ) {
                self.workspace.tool = tool;
                self.dragging = None;
            }
        }
        if wide {
            divide(ui);
            if icon_button(ui, Icon::Globe, "Reset view  ·  Home", TEXT) {
                *q = Some(Action::Home);
            }
        }
        if self.sim.is_none() {
            divide(ui);
            snap(
                ui,
                Icon::Grid,
                &mut self.snap,
                &[0.1, 0.25, 0.5, 1., 2., 5.],
                " m",
                "Translation snapping",
            );
            if medium {
                snap(
                    ui,
                    Icon::Rotate,
                    &mut self.workspace.angle_snap,
                    &[1., 5., 10., 15., 30., 45., 90.],
                    "°",
                    "Rotation snapping",
                );
                snap(
                    ui,
                    Icon::Scale,
                    &mut self.workspace.scale_snap,
                    &[0.05, 0.1, 0.25, 0.5, 1.],
                    "",
                    "Scale snapping",
                );
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if control(
                ui,
                Icon::Expand,
                "",
                23.,
                TEXT,
                if self.immersive { SELECT } else { BUTTON },
            )
            .on_hover_text("Immersive viewport  ·  F11")
            .clicked()
            {
                *q = Some(Action::Immersive);
            }
            let opts = control(ui, Icon::Settings, "", 28., TEXT, BUTTON);
            popup(ui, opts, |ui| {
                ui.checkbox(&mut self.workspace.show_axes, "Show axes");
                ui.checkbox(&mut self.workspace.show_post, "Post Processing Preview");
                ui.checkbox(&mut self.grid, "Show grid");
                if ui
                    .selectable_label(self.workspace.game_view, "Game View")
                    .clicked()
                {
                    *q = Some(Action::GameView);
                }
                ui.label("Camera speed");
                ui.add(Slider::new(&mut self.workspace.speed, 0.1..=3.).fixed_decimals(1));
                item(
                    ui,
                    q,
                    "Focus selected",
                    Action::Focus,
                    self.doc.selected.is_some(),
                );
                item(ui, q, "Reset view", Action::Home, true);
            });
            if wide {
                divide(ui);
                let bg = if self.grid { GOLD } else { BUTTON };
                if control(
                    ui,
                    Icon::Grid,
                    "",
                    21.,
                    if self.grid { BLACK } else { TEXT },
                    bg,
                )
                .on_hover_text("Toggle grid  ·  G")
                .clicked()
                {
                    *q = Some(Action::Grid);
                }
            }
            let show = control(ui, Icon::Eye, "", 27., TEXT, BUTTON);
            popup(ui, show, |ui| {
                ui.checkbox(&mut self.grid, "Grid");
                ui.checkbox(&mut self.workspace.show_axes, "Axes");
                ui.checkbox(&mut self.workspace.show_post, "Post Processing Preview");
                if ui.button("Show All Actors").clicked() {
                    self.workspace.hidden.clear();
                    ui.memory_mut(|m| m.close_popup());
                }
            });
            let mode = format!("{:?}", self.shading);
            let res = dropdown(
                ui,
                Icon::Sun,
                &mode,
                if mode == "Lit" { 54. } else { 99. },
                TEXT,
                BUTTON,
            );
            popup(ui, res, |ui| {
                for m in Shading::ALL {
                    if ui
                        .selectable_value(&mut self.shading, m, format!("{m:?}"))
                        .clicked()
                    {
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
            });
            if wide {
                let res = control(
                    ui,
                    Icon::Focus,
                    &format!("{:.1}", self.workspace.speed),
                    52.,
                    MUTED,
                    PANEL,
                )
                .on_hover_text("Camera speed");
                popup(ui, res, |ui| {
                    ui.add(Slider::new(&mut self.workspace.speed, 0.1..=3.).fixed_decimals(1));
                });
            }
            use crate::camera::Projection;
            let shot_preview = self.dope.preview_shot
                && self
                    .preview_frame()
                    .is_some_and(|frame| self.doc.scene.camera_at(frame).is_some());
            let camera_label = if self.free_camera.is_some() || shot_preview {
                "Shot Camera"
            } else {
                self.camera.projection.label()
            };
            let camera = dropdown(ui, Icon::Camera, camera_label, 110., TEXT, BUTTON)
                .on_hover_text("Viewport Type");
            popup(ui, camera, |ui| {
                ui.label(RichText::new("VIEWPORT TYPE").small().color(MUTED));
                for (projection, shortcut) in Projection::ALL.into_iter().zip([
                    "Alt+G",
                    "Alt+J",
                    "Alt+Shift+J",
                    "Alt+H",
                    "Alt+Shift+H",
                    "Alt+K",
                    "Alt+Shift+K",
                ]) {
                    if ui
                        .selectable_label(
                            camera_label == projection.label(),
                            format!("{}  ({shortcut})", projection.label()),
                        )
                        .clicked()
                    {
                        *q = Some(Action::Projection(projection));
                        ui.memory_mut(|m| m.close_popup());
                    }
                }
                ui.separator();
                let editable_view = self.free_camera.is_none() && self.preview_frame().is_none();
                ui.add_enabled_ui(
                    editable_view && self.camera.projection == Projection::Perspective,
                    |ui| {
                        let mut custom = self.camera.fov_deg.is_some();
                        if ui.checkbox(&mut custom, "Override Field of View").changed() {
                            self.camera.fov_deg = custom.then_some(45.);
                        }
                        if let Some(fov) = &mut self.camera.fov_deg {
                            ui.add(
                                DragValue::new(fov)
                                    .range(15. ..=110.)
                                    .speed(0.5)
                                    .suffix("°"),
                            )
                            .on_hover_text("Vertical field of view. Editor viewport only.");
                        }
                    },
                );
                ui.collapsing("Bookmarks", |ui| {
                    for slot in 1..=9 {
                        let bookmark = self
                            .doc
                            .scene
                            .bookmarks
                            .iter()
                            .find(|bookmark| bookmark.slot == slot);
                        ui.horizontal(|ui| {
                            ui.label(format!("{slot}"));
                            for (label, width, enabled, action) in [
                                (
                                    bookmark.map_or("Empty", |mark| mark.projection.label()),
                                    88.,
                                    bookmark.is_some(),
                                    Action::JumpBookmark(slot),
                                ),
                                (
                                    "Set",
                                    36.,
                                    editable_view && self.sim.is_none(),
                                    Action::SaveBookmark(slot),
                                ),
                                (
                                    "Clear",
                                    42.,
                                    bookmark.is_some() && self.sim.is_none(),
                                    Action::ClearBookmark(slot),
                                ),
                            ] {
                                if ui
                                    .add_enabled(
                                        enabled,
                                        Button::new(label).min_size(vec2(width, 21.)),
                                    )
                                    .clicked()
                                {
                                    *q = Some(action);
                                    if matches!(action, Action::JumpBookmark(_)) {
                                        ui.memory_mut(|m| m.close_popup());
                                    }
                                }
                            }
                        });
                    }
                });
                ui.separator();
                item(
                    ui,
                    q,
                    "Save view as Shot Camera",
                    Action::SaveShotCamera,
                    self.sim.is_none()
                        && self.camera.projection == Projection::Perspective
                        && !shot_preview,
                );
                let pilot = if self.free_camera.is_some() {
                    "Eject to free view"
                } else {
                    "Pilot Shot Camera"
                };
                item(
                    ui,
                    q,
                    pilot,
                    Action::PilotShotCamera,
                    self.sim.is_none() && self.doc.scene.shot_camera.is_some(),
                );
                if ui
                    .selectable_label(self.workspace.game_view, "Game View")
                    .clicked()
                {
                    *q = Some(Action::GameView);
                }
                ui.checkbox(&mut self.timeline_open, "Animation controls");
                item(ui, q, "Reset perspective", Action::Home, true);
                item(
                    ui,
                    q,
                    "Frame selected",
                    Action::Focus,
                    self.doc.selected.is_some(),
                );
            });
        });
    }
}

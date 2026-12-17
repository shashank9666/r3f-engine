use super::*;

fn tab(ui: &mut Ui, ico: Icon, title: &str, width: f32, active: bool) -> bool {
    let res = control(
        ui,
        ico,
        title,
        width,
        if active { TEXT } else { MUTED },
        if active { PANEL } else { TITLE },
    );
    if active {
        let r = res.rect;
        ui.painter().rect_filled(
            Rect::from_min_size(r.min + vec2(2., 0.), vec2(r.width() - 4., 1.4)),
            1,
            SELECT,
        );
    }
    res.clicked()
}
fn header(ui: &mut Ui, title: &str, filter: &str) -> bool {
    let id = ui.id().with(title);
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(true));
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 22.), Sense::click());
    if res.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    let opened = open || !filter.is_empty();
    ui.painter()
        .rect_filled(r, 0, if res.hovered() { HOVER } else { FIELD });
    glyph(
        ui.painter(),
        r.left_center() + vec2(10., 0.),
        if opened { Icon::Down } else { Icon::Arrow },
        MUTED,
    );
    label(
        ui.painter(),
        r.left_center() + vec2(20., 0.),
        title,
        11.5,
        TEXT,
    );
    opened
}
fn prop(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    let r = strip(ui, 23., PANEL);
    let w = (r.width() * 0.34).clamp(84., 142.);
    label(
        ui.painter(),
        r.left_center() + vec2(15., 0.),
        title,
        11.5,
        TEXT,
    );
    ui.painter()
        .vline(r.left() + w - 5., r.y_range(), Stroke::new(1_f32, STRIP));
    let mut row = local(
        ui,
        Rect::from_min_max(r.min + vec2(w, 1.), r.max - vec2(4., 1.)),
    );
    row.spacing_mut().item_spacing.x = 2.;
    content(&mut row);
}
fn post_number(
    ui: &mut Ui,
    title: &str,
    value: &mut f32,
    default: f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
) {
    ui.push_id(title, |ui| {
        prop(ui, title, |ui| {
            ui.add(
                DragValue::new(value)
                    .range(range)
                    .speed(if suffix.is_empty() { 0.01 } else { 0.2 })
                    .fixed_decimals(2)
                    .suffix(suffix),
            );
            if icon_button(ui, Icon::Reset, "Reset to default", MUTED) {
                *value = default;
            }
        });
    });
}

fn vector(
    ui: &mut Ui,
    title: &str,
    value: &mut [f32; 3],
    limits: (f32, f32),
    speed: f32,
    default: [f32; 3],
    uniform: bool,
) {
    prop(ui, title, |ui| {
        let width = ((ui.available_width() - 26.) / 3.).floor();
        for (i, color) in AXES.into_iter().enumerate() {
            let res = ui
                .scope(|ui| {
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = BLACK;
                    ui.add_sized(
                        [width, 18.],
                        DragValue::new(&mut value[i])
                            .speed(speed)
                            .range(limits.0..=limits.1)
                            .fixed_decimals(2),
                    )
                })
                .inner;
            let r = res.rect;
            ui.painter().rect_filled(
                Rect::from_min_size(r.left_top() + vec2(1., 2.), vec2(2., r.height() - 4.)),
                1,
                color,
            );
            if uniform && res.changed() {
                *value = [value[i]; 3];
            }
            res.on_hover_text(format!(
                "{title} {}{}",
                ["X", "Y", "Z"][i],
                if uniform { " · uniform sphere" } else { "" }
            ));
        }
        if control(ui, Icon::Reset, "", 18., MUTED, PANEL)
            .on_hover_text("Reset to default")
            .clicked()
        {
            *value = default;
        }
    });
}

fn post_effect_fields(
    ui: &mut Ui,
    post: &mut crate::stage::PostProcess,
    base: crate::stage::PostProcess,
) {
    ui.add_enabled_ui(post.enabled, |ui| {
        if header(ui, "Lighting & Glow", "") {
            post_number(
                ui,
                "Bloom Intensity",
                &mut post.bloom_intensity,
                base.bloom_intensity,
                0. ..=2.,
                "",
            );
            post_number(
                ui,
                "Bloom Threshold",
                &mut post.bloom_threshold,
                base.bloom_threshold,
                0. ..=4.,
                "",
            );
            post_number(
                ui,
                "Ambient Occlusion",
                &mut post.ambient_occlusion,
                base.ambient_occlusion,
                0. ..=1.,
                "",
            );
        }
        if header(ui, "Camera & Focus", "") {
            post_number(
                ui,
                "Depth of Field",
                &mut post.dof_strength,
                base.dof_strength,
                0. ..=1.,
                "",
            );
            post_number(
                ui,
                "Focus Distance",
                &mut post.focus_distance,
                base.focus_distance,
                0.1..=500.,
                " m",
            );
            post_number(
                ui,
                "Focus Range",
                &mut post.focus_range,
                base.focus_range,
                0.1..=60.,
                " m",
            );
            post_number(
                ui,
                "Camera Motion Blur",
                &mut post.motion_blur,
                base.motion_blur,
                0. ..=1.,
                "",
            );
        }
        if header(ui, "Color Grade", "") {
            post_number(
                ui,
                "Saturation",
                &mut post.saturation,
                base.saturation,
                0. ..=2.,
                "",
            );
            post_number(
                ui,
                "Contrast",
                &mut post.contrast,
                base.contrast,
                0. ..=2.,
                "",
            );
        }
        if header(ui, "Lens & Finishing", "") {
            post_number(
                ui,
                "Vignette Intensity",
                &mut post.vignette_intensity,
                base.vignette_intensity,
                0. ..=1.,
                "",
            );
            post_number(
                ui,
                "Vignette Radius",
                &mut post.vignette_radius,
                base.vignette_radius,
                0. ..=1.,
                "",
            );
            post_number(
                ui,
                "Vignette Softness",
                &mut post.vignette_softness,
                base.vignette_softness,
                0.01..=1.,
                "",
            );
            post_number(
                ui,
                "Film Grain",
                &mut post.film_grain,
                base.film_grain,
                0. ..=1.,
                "",
            );
            post_number(
                ui,
                "Chromatic Aberration",
                &mut post.chromatic_aberration,
                base.chromatic_aberration,
                0. ..=1.,
                "",
            );
            post_number(
                ui,
                "Lens Distortion",
                &mut post.lens_distortion,
                base.lens_distortion,
                -1. ..=1.,
                "",
            );
            post_number(ui, "Sharpen", &mut post.sharpen, base.sharpen, 0. ..=1., "");
            prop(ui, "FXAA", |ui| {
                ui.checkbox(&mut post.fxaa, "Screen-space edge AA");
                if icon_button(ui, Icon::Reset, "Reset FXAA", MUTED) {
                    post.fxaa = base.fxaa;
                }
            });
        }
    });
}

fn properties(ui: &mut Ui, o: &mut Object, search: &str, category: usize) {
    ui.spacing_mut().item_spacing.y = 1.;
    let visible =
        |name: &str, tab: usize| (category == 0 || category == tab) && name.contains(search);
    if visible("transform location position rotation scale mobility", 1)
        && header(ui, "Transform", search)
    {
        vector(
            ui,
            "Location",
            &mut o.position,
            (-1000., 1000.),
            0.025,
            [0.; 3],
            false,
        );
        vector(
            ui,
            "Rotation",
            &mut o.rotation,
            (-360., 360.),
            0.5,
            [0.; 3],
            false,
        );
        vector(
            ui,
            "Scale",
            &mut o.size,
            (0.05, 100.),
            0.02,
            [1.; 3],
            o.shape == Primitive::Sphere,
        );
        if o.volume.is_none() {
            prop(ui, "Mobility", |ui| {
                for (value, name) in [(false, "Static"), (true, "Movable")] {
                    if control(
                        ui,
                        Icon::None,
                        name,
                        77.,
                        TEXT,
                        if o.dynamic == value { SELECT } else { BLACK },
                    )
                    .clicked()
                    {
                        o.dynamic = value;
                        if value {
                            o.animate_in_physics = false;
                        }
                    }
                }
            });
        }
    }
    if let Some(volume) = &mut o.volume {
        use crate::volumes::Volume;
        if !header(ui, volume.label(), "") {
            return;
        }
        match volume {
            Volume::Blocking => {
                ui.weak("A solid box collider in Play. Invisible in Game View.");
                prop(ui, "Friction", |ui| {
                    ui.add(Slider::new(&mut o.friction, 0. ..=1.));
                });
                prop(ui, "Restitution", |ui| {
                    ui.add(Slider::new(&mut o.restitution, 0. ..=1.));
                });
            }
            Volume::CameraBlocking => {
                ui.weak("Stops the free perspective camera at the bounds during Play. Shot camera keys are not changed.");
            }
            Volume::Physics { gravity_y } => {
                prop(ui, "Local Gravity", |ui| {
                    ui.add(
                        DragValue::new(gravity_y)
                            .range(-50. ..=50.)
                            .speed(0.1)
                            .suffix(" m/s^2"),
                    );
                });
                ui.weak("Applies while a dynamic body's center is inside the volume.");
            }
            Volume::Trigger => {
                ui.weak("A non-blocking sensor. Enter and exit events appear in the Output Log and run attached actor Blueprint overlap events.");
            }
            Volume::KillZ => {
                ui.weak("Despawn dynamic actors that enter this box in Play. Stop restores the authored scene. R3F is Y-up.");
            }
            Volume::PostProcess { settings } => {
                ui.weak("These settings override the level grade when the perspective camera is inside the box.");
                ui.checkbox(&mut settings.enabled, "Enable this local grade");
                post_effect_fields(ui, settings, crate::stage::PostProcess::default());
            }
            Volume::CullDistance { distance_m } => {
                prop(ui, "Draw Distance", |ui| {
                    ui.add(
                        DragValue::new(distance_m)
                            .range(1. ..=750.)
                            .speed(0.5)
                            .suffix(" m"),
                    );
                });
                ui.weak("While the perspective camera is inside, hide objects beyond this distance without changing physics.");
            }
        }
        return;
    }
    if visible("static mesh shape geometry", 2) && header(ui, "Static Mesh", search) {
        prop(ui, "Mesh", |ui| {
            if ui
                .selectable_value(&mut o.shape, Primitive::Box, "Cube")
                .clicked()
            {
                o.shape = Primitive::Box;
            }
            if ui
                .selectable_value(&mut o.shape, Primitive::Sphere, "Sphere")
                .clicked()
            {
                o.size = [o.size[0]; 3];
                for key in &mut o.keys {
                    key.size = [key.size[0]; 3];
                }
            }
        });
    }
    if visible("materials color surface", 2) && header(ui, "Materials", search) {
        prop(ui, "Element 0", |ui| {
            ui.color_edit_button_srgb(&mut o.color);
            let [r, g, b] = o.color;
            ui.label(format!("#{r:02X}{g:02X}{b:02X}"));
        });
        prop(ui, "Presets", |ui| {
            for rgb in [
                [255, 96, 39],
                [255, 178, 56],
                [224, 226, 213],
                [35, 167, 161],
                [72, 135, 234],
                [142, 103, 219],
                [63, 80, 102],
            ] {
                let [r, g, b] = rgb;
                let (rect, res) = ui.allocate_exact_size(vec2(20., 16.), Sense::click());
                ui.painter()
                    .rect_filled(rect.shrink(1.), 2, Color32::from_rgb(r, g, b));
                if o.color == rgb || res.hovered() {
                    ui.painter().rect_stroke(
                        rect,
                        2,
                        Stroke::new(1_f32, TEXT),
                        StrokeKind::Outside,
                    );
                }
                if res.clicked() {
                    o.color = rgb;
                }
            }
        });
    }
    if visible(
        "physics simulate dynamic friction restitution bounce collider contact signal animate kinematic",
        3,
    ) && header(ui, "Physics", search)
    {
        prop(ui, "Simulate Physics", |ui| {
            if ui.checkbox(&mut o.dynamic, "").changed() && o.dynamic {
                o.animate_in_physics = false;
            }
        });
        prop(ui, "Animate in Physics", |ui| {
            let stable = o.keys.first().is_none_or(|key| o.keys.iter().all(|k| k.size == key.size));
            let response = ui.add_enabled(stable || o.animate_in_physics, Checkbox::new(&mut o.animate_in_physics, ""));
            if response.changed() && o.animate_in_physics {
                o.dynamic = false;
            }
            response.on_disabled_hover_text("Use the same size at every transform key.");
        });
        prop(ui, "Contact Signal", |ui| {
            ui.checkbox(&mut o.contact_signal, "")
                .on_hover_text("Turns this actor green on its first physics contact until Stop.");
        });
        if o.animate_in_physics && o.keys.is_empty() {
            ui.weak("Add transform keys to animate this collider.");
        }
        for (title, val) in [
            ("Friction", &mut o.friction),
            ("Restitution", &mut o.restitution),
        ] {
            prop(ui, title, |ui| {
                ui.spacing_mut().slider_width = ui.available_width() - 57.;
                ui.add(Slider::new(val, 0.0..=1.0).fixed_decimals(2));
            });
        }
    }
}

fn environment_row(
    ui: &mut Ui,
    name: &str,
    kind: &str,
    icon: Icon,
    depth: u32,
    folder_open: Option<bool>,
) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 20.), Sense::click());
    let p = ui.painter();
    let c = r.left_center() + vec2(71. + depth as f32 * 15., 0.);
    if response.hovered() {
        p.rect_filled(r, 0, HOVER);
    } else if folder_open.is_some() {
        p.rect_filled(r, 0, Color32::from_rgb(35, 38, 43));
    }
    if let Some(open) = folder_open {
        glyph(
            p,
            c - vec2(13., 0.),
            if open { Icon::Down } else { Icon::Arrow },
            MUTED,
        );
    }
    glyph(p, c, icon, if folder_open.is_some() { GOLD } else { MUTED });
    label(
        &ui.painter_at(Rect::from_min_max(r.min, r.max - vec2(108., 0.))),
        c + vec2(14., 0.),
        name,
        11.8,
        TEXT,
    );
    label(p, r.right_center() - vec2(104., 0.), kind, 11., MUTED);
    response
}

fn folder_row(ui: &mut Ui, name: &str, depth: u32, default_open: bool) -> bool {
    let id = ui.id().with(("environment-folder", name));
    let mut open = ui.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(default_open));
    if environment_row(ui, name, "Folder", Icon::Folder, depth, Some(open)).clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    open
}

impl Editor {
    pub(super) fn dock(&mut self, ctx: &Context, q: &mut Option<Action>) {
        if !self.workspace.show_tree && !self.workspace.show_details {
            self.workspace.show_dock = false;
            return;
        }
        let width = ctx.screen_rect().width();
        SidePanel::right("right-dock")
            .frame(Frame::NONE.fill(BLACK).inner_margin(2))
            .resizable(true)
            .default_width((width * 0.264).max(344.))
            .width_range(338.0..=(width * 0.49).min(620.))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let h = ui.available_height();
                if self.workspace.show_tree && self.workspace.show_details {
                    TopBottomPanel::top("outliner")
                        .frame(Frame::NONE.fill(PANEL))
                        .resizable(true)
                        .default_height(
                            h * if self.doc.scene.landscape.is_some() {
                                0.48
                            } else {
                                0.36
                            },
                        )
                        .height_range(126.0..=(h - 145.).max(126.))
                        .show_inside(ui, |ui| self.outliner(ui, q));
                    ui.add_space(4.);
                } else if self.workspace.show_tree {
                    self.outliner(ui, q);
                    return;
                }
                if self.workspace.show_details {
                    self.details(ui, q);
                }
            });
    }
    fn outliner(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        ui.spacing_mut().item_spacing.y = 0.;
        ui.painter().rect_filled(ui.max_rect(), 0, PANEL);
        let r = strip(ui, 23., TITLE);
        let mut tabs = local(ui, r);
        tabs.spacing_mut().interact_size.y = 22.;
        if tab(
            &mut tabs,
            Icon::Outliner,
            "Outliner",
            112.,
            !self.workspace.layers,
        ) {
            self.workspace.layers = false;
        }
        if !self.workspace.layers && icon_button(&mut tabs, Icon::Close, "Close Outliner", MUTED) {
            self.workspace.show_tree = false;
        }
        if tab(
            &mut tabs,
            Icon::Layers,
            "Layers",
            92.,
            self.workspace.layers,
        ) {
            self.workspace.layers = true;
        }
        let r = strip(ui, 31., PANEL);
        let mut tools = local(ui, r.shrink2(vec2(5., 2.)));
        let filters = control(
            &mut tools,
            Icon::Filter,
            "",
            22.,
            if self.workspace.filter == 0 {
                TEXT
            } else {
                BLUE
            },
            PANEL,
        );
        popup(&tools, filters, |ui| {
            for (i, name) in ["All Actors", "Movable", "Static", "Visible", "Hidden"]
                .iter()
                .enumerate()
            {
                if ui
                    .selectable_value(&mut self.workspace.filter, i, *name)
                    .clicked()
                {
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
        search(&mut tools, &mut self.workspace.query, r.width() - 90.);
        if icon_button(&mut tools, Icon::Eye, "Show all actors", TEXT) {
            self.workspace.hidden.clear();
        }
        let opts = control(&mut tools, Icon::Settings, "", 22., MUTED, PANEL);
        popup(&tools, opts, |ui| {
            ui.checkbox(&mut self.workspace.tree_collapsed, "Collapse level");
            if ui.button("Clear filters").clicked() {
                self.workspace.filter = 0;
                self.workspace.query.clear();
                ui.memory_mut(|m| m.close_popup());
            }
        });
        let r = strip(ui, 20., FIELD);
        glyph(
            ui.painter(),
            r.left_center() + vec2(11., 0.),
            Icon::Eye,
            MUTED,
        );
        glyph(
            ui.painter(),
            r.left_center() + vec2(32., 0.),
            Icon::Pin,
            MUTED,
        );
        label(
            ui.painter(),
            r.left_center() + vec2(52., 0.),
            "Item Label",
            11.5,
            TEXT,
        );
        label(
            ui.painter(),
            r.right_center() - vec2(104., 0.),
            "Type",
            11.5,
            TEXT,
        );
        let h = (ui.available_height() - 27.).max(22.);
        let filter = self.workspace.query.trim().to_lowercase();
        let mut count = 0;
        let layered = self.workspace.layers;
        let remaining = ui.available_width();
        ui.allocate_ui_with_layout(vec2(remaining, h), Layout::top_down(Align::Min), |ui| {
            ui.set_min_height(h);
            ui.painter().rect_filled(ui.max_rect(), 0, STRIP);
            ScrollArea::vertical()
                .id_salt("actor-rows")
                .auto_shrink([false, false])
                .max_height(h)
                .show(ui, |ui| {
                    let r = strip(ui, 19., Color32::from_rgb(41, 47, 54));
                    let center = r.left_center();
                    let collapsed = self.workspace.tree_collapsed;
                    glyph(
                        ui.painter(),
                        center + vec2(52., 0.),
                        if collapsed { Icon::Arrow } else { Icon::Down },
                        MUTED,
                    );
                    glyph(ui.painter(), center + vec2(70., 0.), Icon::World, MUTED);
                    label(
                        &ui.painter_at(Rect::from_min_max(r.min, r.max - vec2(107., 0.))),
                        center + vec2(81., 0.),
                        &format!("{} (Editor)", self.doc.scene.name),
                        11.5,
                        TEXT,
                    );
                    label(
                        ui.painter(),
                        r.right_center() - vec2(104., 0.),
                        "World",
                        11.5,
                        MUTED,
                    );
                    if ui
                        .interact(r, ui.id().with("level"), Sense::click())
                        .clicked()
                    {
                        self.workspace.tree_collapsed = !collapsed;
                    }
                    if collapsed {
                        return;
                    }
                    if !layered && self.workspace.filter == 0 {
                        self.environment_tree(ui, q, &filter);
                    }
                    for level in 0..if layered { 2 } else { 1 } {
                        if layered {
                            let r = strip(ui, 20., PANEL);
                            glyph(
                                ui.painter(),
                                r.left_center() + vec2(72., 0.),
                                Icon::Folder,
                                GOLD,
                            );
                            label(
                                ui.painter(),
                                r.left_center() + vec2(86., 0.),
                                if level == 0 { "Movable" } else { "Static" },
                                12.,
                                TEXT,
                            );
                        }
                        for (i, o) in self.doc.scene.objects.iter().enumerate() {
                            let hidden = self.workspace.hidden.contains(&i);
                            if layered && o.dynamic != (level == 0) {
                                continue;
                            }
                            if !match self.workspace.filter {
                                1 => o.dynamic,
                                2 => !o.dynamic,
                                3 => !hidden,
                                4 => hidden,
                                _ => true,
                            } {
                                continue;
                            }
                            if !o.name.to_lowercase().contains(&filter) {
                                continue;
                            }
                            count += 1;
                            let selected = self.doc.selected == Some(i);
                            let (r, res) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 19.),
                                Sense::click(),
                            );
                            let bg = if selected {
                                SELECT
                            } else if res.hovered() {
                                HOVER
                            } else if count % 2 == 0 {
                                Color32::from_gray(28)
                            } else {
                                Color32::from_gray(32)
                            };
                            ui.painter().rect_filled(r, 0, bg);
                            let c = r.left_center();
                            let clr = if hidden {
                                MUTED.gamma_multiply(0.6)
                            } else {
                                TEXT
                            };
                            if res.hovered() || hidden || selected {
                                glyph(
                                    ui.painter(),
                                    c + vec2(11., 0.),
                                    if hidden { Icon::Hidden } else { Icon::Eye },
                                    clr,
                                );
                            }
                            let offset = if layered { 92. } else { 71. };
                            glyph(
                                ui.painter(),
                                c + vec2(offset, 0.),
                                if o.shape == Primitive::Box {
                                    Icon::Box
                                } else {
                                    Icon::Sphere
                                },
                                clr,
                            );
                            label(
                                &ui.painter_at(Rect::from_min_max(r.min, r.max - vec2(108., 0.))),
                                c + vec2(offset + 12., 0.),
                                &o.name,
                                11.8,
                                clr,
                            );
                            label(
                                ui.painter(),
                                r.right_center() - vec2(104., 0.),
                                if let Some(kind) = o.volume {
                                    kind.label()
                                } else if o.dynamic {
                                    "RigidBodyActor"
                                } else {
                                    "StaticMeshActor"
                                },
                                11.,
                                MUTED,
                            );
                            if res.clicked() {
                                if res
                                    .interact_pointer_pos()
                                    .is_some_and(|pos| pos.x < c.x + 24.)
                                {
                                    if hidden {
                                        self.workspace.hidden.remove(&i);
                                    } else {
                                        self.workspace.hidden.insert(i);
                                    }
                                } else {
                                    self.doc.selected = Some(i);
                                    self.workspace.world = false;
                                    self.workspace.show_details = true;
                                }
                            }
                            if res.double_clicked() {
                                self.doc.selected = Some(i);
                                *q = Some(Action::Focus);
                            }
                            if res.secondary_clicked() {
                                self.doc.selected = Some(i);
                            }
                            res.context_menu(|ui| {
                                item(ui, q, "Focus", Action::Focus, true);
                                item(
                                    ui,
                                    q,
                                    "Duplicate",
                                    Action::Duplicate,
                                    self.sim.is_none() && self.doc.scene.objects.len() < LIMIT,
                                );
                                item(ui, q, "Delete", Action::Delete, self.sim.is_none());
                            });
                        }
                    }
                });
        });
        let r = strip(ui, 27., FIELD);
        let total = self.doc.scene.objects.len();
        let msg = if count != total && !self.workspace.tree_collapsed {
            format!("{count} of {total} actors")
        } else {
            format!("{total} actors")
        };
        label(
            ui.painter(),
            r.left_center() + vec2(10., 0.),
            &format!("{msg} ({} selected)", self.doc.selected.is_some() as usize),
            11.5,
            TEXT,
        );
    }

    fn environment_tree(&mut self, ui: &mut Ui, q: &mut Option<Action>, filter: &str) {
        let Some(land) = &self.doc.scene.landscape else {
            return;
        };
        let group_matches = |names: &[&str]| {
            filter.is_empty()
                || names
                    .iter()
                    .any(|n| n.to_ascii_lowercase().contains(filter))
        };
        let mut frame = None;
        if let Some(distance) = land.hlod_distance {
            if group_matches(&["HLOD", "Terrain Proxies", "Proxy Tile"])
                && folder_row(ui, "HLOD", 1, true)
            {
                if folder_row(ui, "Terrain Proxies", 2, false) {
                    for z in 0..land.tile_count() {
                        for x in 0..land.tile_count() {
                            let center = land.tile_center(x, z);
                            let eye = self.camera.eye();
                            let tier = if glam::Vec2::new(eye.x - center.x, eye.z - center.z)
                                .length()
                                > distance
                            {
                                "Proxy"
                            } else {
                                "Detail"
                            };
                            if environment_row(
                                ui,
                                &format!("Tile {x},{z}"),
                                tier,
                                Icon::Grid,
                                3,
                                None,
                            )
                            .clicked()
                            {
                                frame = Some(center);
                            }
                        }
                    }
                }
            }
        }
        let lights = [
            ("Directional Light", "Environment", Icon::Sun),
            ("Sky Atmosphere", "Procedural Sky", Icon::Globe),
            ("Sky Fill", "Environment", Icon::Sun),
            ("Height Haze", "Depth Haze", Icon::Layers),
            ("Procedural Clouds", "Sky Shading", Icon::World),
        ];
        if group_matches(&[
            "Lighting",
            "Directional Light",
            "Sky Atmosphere",
            "Sky Fill",
            "Height Haze",
            "Procedural Clouds",
        ]) && folder_row(ui, "Lighting", 1, true)
        {
            for (name, kind, icon) in lights {
                if (filter.is_empty()
                    || "lighting".contains(filter)
                    || name.to_ascii_lowercase().contains(filter))
                    && environment_row(ui, name, kind, icon, 2, None)
                        .on_hover_text("Open environment settings")
                        .clicked()
                {
                    self.workspace.post_tab = false;
                    self.workspace.world = true;
                    self.workspace.show_details = true;
                }
            }
        }
        if group_matches(&["Landscape", "Manage Landscape", "Terrain Component"])
            && folder_row(ui, "Landscape", 1, false)
        {
            if environment_row(
                ui,
                "Manage Landscape",
                "Terrain Settings",
                Icon::Settings,
                2,
                None,
            )
            .clicked()
            {
                *q = Some(Action::SelectWorkspace(2));
            }
            for z in 0..land.tile_count() {
                for x in 0..land.tile_count() {
                    if environment_row(
                        ui,
                        &format!("Component {x},{z}"),
                        "Landscape Tile",
                        Icon::World,
                        2,
                        None,
                    )
                    .clicked()
                    {
                        frame = Some(land.tile_center(x, z));
                    }
                }
            }
        }
        if let Some(point) = frame {
            self.focus_terrain_chunk(point);
        }
    }

    fn post_processing(&mut self, ui: &mut Ui, edit: bool) {
        use crate::stage::PostProcess;
        ScrollArea::vertical()
            .id_salt("post_processing_dock")
            .show(ui, |ui| {
                ui.add_space(5.);
                ui.horizontal(|ui| {
                    ui.add_space(9.);
                    ui.label(RichText::new("Post Processing").strong());
                    if ui.small_button("Exposure / Tone Mapping").clicked() {
                        self.workspace.post_tab = false;
                        self.workspace.world = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_space(9.);
                    ui.checkbox(&mut self.workspace.show_post, "Preview in viewport")
                        .on_hover_text("Viewport-only bypass. Does not change the saved grade.");
                });
                if !self.workspace.show_post {
                    ui.weak("Preview is bypassed; changes are still saved to the level.");
                } else if !matches!(self.shading, crate::render::Shading::Lit) {
                    ui.weak("Switch to Lit to preview these effects.");
                }
                let post = &mut self.doc.scene.lighting.post;
                let base = PostProcess::default();
                ui.add_enabled_ui(edit, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(9.);
                        ui.checkbox(&mut post.enabled, "Enable for this level");
                        if ui.small_button("Reset all").clicked() {
                            *post = base.clone();
                        }
                    });
                    ui.add_space(5.);
                    post_effect_fields(ui, post, base);
                    ui.add_space(5.);
                    ui.weak("Motion blur uses camera motion in perspective Lit view.");
                });
            });
    }

    fn details(&mut self, ui: &mut Ui, q: &mut Option<Action>) {
        ui.spacing_mut().item_spacing.y = 0.;
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0, PANEL);
        let r = strip(ui, 23., TITLE);
        let mut tabs = local(ui, r);
        tabs.spacing_mut().interact_size.y = 22.;
        let width = tabs.available_width();
        let world_width = (width * 0.34).clamp(95., 130.);
        let post_width = (width * 0.38).clamp(111., 135.);
        let details_width = (width - world_width - post_width - 24.).clamp(60., 98.);
        if tab(
            &mut tabs,
            Icon::Details,
            "Details",
            details_width,
            !self.workspace.world && !self.workspace.post_tab,
        ) {
            self.workspace.world = false;
            self.workspace.post_tab = false;
        }
        if tab(
            &mut tabs,
            Icon::World,
            "World Settings",
            world_width,
            self.workspace.world && !self.workspace.post_tab,
        ) {
            self.workspace.world = true;
            self.workspace.post_tab = false;
        }
        if tab(
            &mut tabs,
            Icon::Camera,
            "Post Processing",
            post_width,
            self.workspace.post_tab,
        ) {
            self.workspace.post_tab = true;
            self.workspace.world = false;
        }
        if icon_button(&mut tabs, Icon::Close, "Close right-dock settings", MUTED) {
            self.workspace.show_details = false;
        }
        let edit = self.sim.is_none();
        if self.workspace.post_tab {
            self.post_processing(ui, edit);
            return;
        }

        if self.workspace.world {
            ScrollArea::vertical()
                .id_salt("world_and_environment_details")
                .show(ui, |ui| {
                    if !header(ui, "World", "") {
                        return;
                    }
                    prop(ui, "Level Name", |ui| {
                        ui.add_enabled(
                            edit,
                            TextEdit::singleline(&mut self.doc.scene.name)
                                .char_limit(64)
                                .desired_width(ui.available_width()),
                        );
                    });
                    if header(ui, "Game Mode", "") {
                        let bp = &mut self.doc.scene.blueprints;
                        let choices = bp.classes.iter().filter(|class| class.kind == crate::blueprint::Kind::GameMode)
                            .map(|class| (class.id, class.name.as_str())).collect::<Vec<_>>();
                        let selected = choices.iter().find_map(|(id, name)| (Some(*id) == bp.world_mode).then_some(*name)).unwrap_or("Inherit Project Default");
                        prop(ui, "GameMode Override", |ui| {
                            ui.add_enabled_ui(edit, |ui| {
                                ComboBox::from_id_salt("details_gamemode_override").selected_text(selected).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut bp.world_mode, None, "Inherit Project Default");
                                    for (id, name) in &choices { ui.selectable_value(&mut bp.world_mode, Some(*id), *name); }
                                });
                            });
                        });
                        if choices.is_empty() {
                            ui.weak("Create a GameMode class from the Blueprints toolbar to override it.");
                        }
                    }
                    prop(ui, "Override Gravity", |ui| {
                        let mut enabled = self.doc.scene.gravity_y.is_some();
                        if ui.add_enabled(edit, Checkbox::new(&mut enabled, "")).changed() {
                            self.doc.scene.gravity_y = enabled.then_some(-9.81);
                        }
                    });
                    prop(ui, "World Gravity Y", |ui| {
                        if let Some(y) = &mut self.doc.scene.gravity_y {
                            ui.add_enabled(edit, DragValue::new(y).range(-50. ..=50.).speed(0.1).suffix(" m/s^2"));
                        } else { ui.label("-9.81 m/s^2"); }
                    });
                    prop(ui, "Physics", |ui| {
                        ui.label("Rapier  ·  60 Hz");
                    });
                    prop(ui, "Grid", |ui| {
                        ui.checkbox(&mut self.grid, "Show grid (G)").on_hover_text(
                            "Show the regular viewport grid. Component boundaries are a separate Landscape Manage option.",
                        );
                    });
                    prop(ui, "Camera speed", |ui| {
                        ui.add(Slider::new(&mut self.workspace.speed, 0.1..=3.));
                    });
                    if header(ui, "Color & Environment", "") {
                        ui.add_enabled_ui(edit, |ui| {
                            use crate::stage::{Lighting, ToneMap};
                            let light = &mut self.doc.scene.lighting;
                            prop(ui, "Tone Mapping", |ui| {
                                ComboBox::from_id_salt("tone_mapping")
                                    .selected_text(light.tone_mapping.label())
                                    .show_ui(ui, |ui| {
                                        for mode in ToneMap::ALL {
                                            ui.selectable_value(
                                                &mut light.tone_mapping,
                                                mode,
                                                mode.label(),
                                            );
                                        }
                                    });
                            });
                            prop(ui, "Exposure", |ui| {
                                ui.add(
                                    DragValue::new(&mut light.exposure_ev)
                                        .speed(0.04)
                                        .range(-6. ..=6.)
                                        .suffix(" EV"),
                                );
                            });
                            prop(ui, "Sky Brightness", |ui| {
                                ui.add(
                                    DragValue::new(&mut light.sky_brightness)
                                        .speed(0.03)
                                        .range(0. ..=4.)
                                        .suffix("×"),
                                );
                            });
                            prop(ui, "Sun Azimuth", |ui| {
                                ui.add(
                                    DragValue::new(&mut light.sun_azimuth)
                                        .speed(1.)
                                        .range(-180. ..=180.)
                                        .suffix("°"),
                                );
                            });
                            prop(ui, "Sun Elevation", |ui| {
                                ui.add(
                                    DragValue::new(&mut light.sun_elevation)
                                        .speed(0.5)
                                        .range(-90. ..=90.)
                                        .suffix("°"),
                                );
                            });
                            for (name, value, range) in [
                                ("Sun Intensity", &mut light.sun_strength, 0. ..=8.),
                                ("Height Haze", &mut light.fog_density, 0. ..=0.08),
                                ("Cloud Cover", &mut light.cloud_cover, 0. ..=1.),
                            ] {
                                prop(ui, name, |ui| {
                                    ui.add(
                                        DragValue::new(value)
                                            .range(range)
                                            .speed(0.001)
                                            .fixed_decimals(3),
                                    );
                                });
                            }
                            prop(ui, "Use Temperature", |ui| {
                                ui.checkbox(&mut light.use_sun_temperature, "Sun color");
                            });
                            prop(ui, "Temperature", |ui| {
                                ui.add_enabled(
                                    light.use_sun_temperature,
                                    DragValue::new(&mut light.sun_temperature_k)
                                        .range(1700. ..=12000.)
                                        .speed(20.)
                                        .suffix(" K"),
                                );
                            });
                            prop(ui, "Sun Disk", |ui| {
                                ui.checkbox(&mut light.sun_disk, "Show in sky");
                            });
                            prop(ui, "Sun Source Angle", |ui| {
                                ui.add_enabled(
                            light.sun_disk,
                            DragValue::new(&mut light.sun_source_angle_deg)
                                .range(0.1..=5.)
                                .speed(0.01)
                                .suffix("°"),
                        )
                        .on_hover_text(
                            "Apparent disk diameter. This does not change the shadow filtering.",
                        );
                            });
                            if ui.button("Reset lighting").clicked() {
                                *light = Lighting::default();
                            }
                        });
                    }
                });
            return;
        }
        let Some(i) = self.doc.selected else {
            ui.add_space(18.);
            ui.centered_and_justified(|ui| ui.label("Select an actor to view details."));
            return;
        };
        let r = strip(ui, 31., PANEL);
        let mut controls = local(ui, r.shrink2(vec2(6., 3.)));
        glyph(
            controls.painter(),
            r.left_center() + vec2(17., 0.),
            Icon::Box,
            TEXT,
        );
        controls.add_space(23.);
        let o = &mut self.doc.scene.objects[i];
        controls.add_enabled(
            edit,
            TextEdit::singleline(&mut o.name)
                .desired_width(r.width() - 182.)
                .frame(false)
                .char_limit(64),
        );
        let add = control(&mut controls, Icon::Plus, "Add", 57., GREEN, BUTTON);
        popup(&controls, add, |ui| self.add_menu(ui, q));
        if icon_button(&mut controls, Icon::Copy, "Duplicate  ·  Ctrl+D", TEXT) && edit {
            *q = Some(Action::Duplicate);
        }
        if icon_button(&mut controls, Icon::Trash, "Delete actor", TEXT) && edit {
            *q = Some(Action::Delete);
        }
        if icon_button(&mut controls, Icon::Focus, "Focus  ·  F", TEXT) {
            *q = Some(Action::Focus);
        }
        let o = &mut self.doc.scene.objects[i];
        let r = strip(ui, 20., SELECT);
        glyph(
            ui.painter(),
            r.left_center() + vec2(15., 0.),
            Icon::Details,
            TEXT,
        );
        label(
            &ui.painter_at(Rect::from_min_max(r.min, r.max - vec2(70., 0.))),
            r.left_center() + vec2(28., 0.),
            &o.name,
            12.,
            TEXT,
        );
        label(
            ui.painter(),
            r.right_center() - vec2(65., 0.),
            "(Instance)",
            11.,
            TEXT,
        );
        let r = strip(ui, 21., STRIP);
        glyph(
            ui.painter(),
            r.left_center() + vec2(36., 0.),
            Icon::Box,
            MUTED,
        );
        label(
            ui.painter(),
            r.left_center() + vec2(48., 0.),
            if o.volume.is_some() {
                "Volume Bounds"
            } else {
                "StaticMeshComponent"
            },
            11.5,
            TEXT,
        );
        let r = strip(ui, 31., PANEL);
        let mut tools = local(ui, r.shrink2(vec2(7., 2.)));
        search(
            &mut tools,
            &mut self.workspace.details_query,
            r.width() - 50.,
        );
        if icon_button(&mut tools, Icon::Reset, "Clear property filters", MUTED) {
            self.workspace.details_query.clear();
            self.workspace.category = 0;
        }
        let r = strip(ui, 25., PANEL);
        let mut filters = local(ui, r.shrink2(vec2(8., 2.)));
        filters.spacing_mut().interact_size.y = 17.;
        for (idx, title, w) in [
            (1, "Transform", 74.),
            (2, "Rendering", 73.),
            (3, "Physics", 61.),
            (0, "All", 38.),
        ] {
            let bg = if self.workspace.category == idx {
                ACTIVE
            } else {
                FIELD
            };
            if control(&mut filters, Icon::None, title, w, TEXT, bg).clicked() {
                self.workspace.category = idx;
            }
        }
        if o.volume.is_none() && ui.button("Open Static Mesh Editor").clicked() {
            *q = Some(Action::OpenMeshInspector);
        }
        let query = self.workspace.details_query.trim().to_lowercase();
        ScrollArea::vertical()
            .id_salt("properties-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if !edit {
                    ui.label("Stop simulation to edit properties.");
                }
                ui.add_enabled_ui(edit, |ui| {
                    properties(ui, o, &query, self.workspace.category)
                });
            });
    }
}

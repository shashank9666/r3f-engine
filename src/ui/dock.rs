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
    let id = ui.id().with("post-search");
    let mut query = ui.data_mut(|data| data.get_temp::<String>(id).unwrap_or_default());
    ui.horizontal(|ui| {
        ui.add(
            TextEdit::singleline(&mut query)
                .hint_text("Search effects...")
                .desired_width((ui.available_width() - 32.).max(80.)),
        );
        if !query.is_empty() && icon_button(ui, Icon::Close, "Clear effect search", MUTED) {
            query.clear();
        }
    });
    ui.data_mut(|data| data.insert_temp(id, query.clone()));
    let query = query.trim().to_lowercase();
    ui.add_space(4.);
    let mut found = false;
    let matches = |label: &str| label.to_lowercase().contains(&query);

    macro_rules! numeric {
        ($u:expr, $label:literal, $field:ident, $range:expr, $suffix:literal, $all:expr) => {
            if $all || matches($label) {
                post_number($u, $label, &mut post.$field, base.$field, $range, $suffix);
            }
        };
    }
    macro_rules! numeric_group {
        ($u:expr, $group:literal; $(($label:literal, $field:ident, $range:expr, $suffix:literal)),+ $(,)?) => {{
            let all = matches($group);
            if all $(|| matches($label))+ {
                found = true;
                if header($u, $group, &query) {
                    $(numeric!($u, $label, $field, $range, $suffix, all);)+
                }
            }
        }};
    }
    if !post.enabled {
        ui.weak("Effects are bypassed. You can edit settings now and enable them when ready.");
    }
    ui.scope(|ui| {
        numeric_group!(ui, "Lighting & Glow";
            ("Bloom Intensity", bloom_intensity, 0. ..=2., ""),
            ("Bloom Threshold", bloom_threshold, 0. ..=4., ""),
            ("Ambient Occlusion", ambient_occlusion, 0. ..=1., ""),
        );
        numeric_group!(ui, "Camera & Focus";
            ("Depth of Field", dof_strength, 0. ..=1., ""),
            ("Focus Distance", focus_distance, 0.1..=500., " m"),
            ("Focus Range", focus_range, 0.1..=60., " m"),
            ("Camera Motion Blur", motion_blur, 0. ..=1., ""),
            ("Tilt Shift", tilt_shift, 0. ..=1., ""),
        );
        numeric_group!(ui, "Color Grade";
            ("Saturation", saturation, 0. ..=2., ""),
            ("Contrast", contrast, 0. ..=2., ""),
            ("Brightness", brightness, -1. ..=1., ""),
            ("Hue Shift", hue_shift_deg, -180. ..=180., " deg"),
            ("Grayscale", grayscale, 0. ..=1., ""),
            ("Sepia", sepia, 0. ..=1., ""),
            ("Gamma", gamma, 0.25..=4., ""),
        );
        if matches("Stylization")
            || matches("Color Depth")
            || matches("Pixelation")
            || matches("Scanlines")
            || matches("Dot Screen")
        {
            found = true;
            if header(ui, "Stylization", &query) {
                let all = matches("Stylization");
                if all || matches("Color Depth") {
                    prop(ui, "Color Depth", |ui| {
                        ui.add(
                            DragValue::new(&mut post.color_depth)
                                .range(2..=8)
                                .suffix(" bits/ch"),
                        )
                        .on_hover_text("8 bits preserves the image; lower values quantize color.");
                        if icon_button(ui, Icon::Reset, "Reset Color Depth", MUTED) {
                            post.color_depth = base.color_depth;
                        }
                    });
                }
                numeric!(ui, "Pixelation", pixelation, 0. ..=32., " px", all);
                numeric!(ui, "Scanlines", scanlines, 0. ..=1., "", all);
                numeric!(ui, "Dot Screen", dot_screen, 0. ..=1., "", all);
            }
        }
        numeric_group!(ui, "Lens & Finishing";
            ("Vignette Intensity", vignette_intensity, 0. ..=1., ""),
            ("Vignette Radius", vignette_radius, 0. ..=1., ""),
            ("Vignette Softness", vignette_softness, 0.01..=1., ""),
            ("Film Grain", film_grain, 0. ..=1., ""),
            ("Chromatic Aberration", chromatic_aberration, 0. ..=1., ""),
            ("Lens Distortion", lens_distortion, -1. ..=1., ""),
            ("Sharpen", sharpen, 0. ..=1., ""),
        );
        if matches("Anti-Aliasing") || matches("FXAA") {
            found = true;
            if header(ui, "Anti-Aliasing", &query) {
                prop(ui, "FXAA", |ui| {
                    ui.checkbox(&mut post.fxaa, "Screen-space edge AA");
                    if icon_button(ui, Icon::Reset, "Reset FXAA", MUTED) {
                        post.fxaa = base.fxaa;
                    }
                });
            }
        }
        numeric_group!(ui, "Depth Diagnostics";
            ("Depth Preview", depth_debug, 0. ..=1., ""),
            ("Depth Outline", depth_outline, 0. ..=1., ""),
        );
        if !found {
            ui.weak("No matching native effects.");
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
                        if !value { o.fracture_bond = None; }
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
            if let Some(mesh) = &o.fracture_mesh {
                ui.label(format!("Fracture Chunk · {} faces", mesh.faces.len()));
                return;
            }
            if o.shape.sphere_octant_sign().is_some() {
                ui.label("Curved Fracture Chunk");
                return;
            }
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
            if ui.checkbox(&mut o.dynamic, "").changed() {
                if o.dynamic { o.animate_in_physics = false; }
                else { o.fracture_bond = None; }
            }
        });
        prop(ui, "Animate in Physics", |ui| {
            let stable = o.keys.first().is_none_or(|key| o.keys.iter().all(|k| k.size == key.size));
            let response = ui.add_enabled(stable || o.animate_in_physics, Checkbox::new(&mut o.animate_in_physics, ""));
            if response.changed() && o.animate_in_physics {
                o.dynamic = false;
                o.fracture_bond = None;
            }
            response.on_disabled_hover_text("Use the same size at every transform key.");
        });
        if let Some(bond) = o.fracture_bond {
            prop(ui, "Fracture Bond", |ui| {
                ui.label(format!("Group {} | {:.2} N·s", bond.group, bond.break_impulse));
                if ui.button("Detach").on_hover_text("Make this chunk independent at the start of Play.").clicked() {
                    o.fracture_bond = None;
                }
            });
        }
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
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.), Sense::hover());
    let id = ui.id().with(("outliner-row", name, kind, depth));
    let response = ui.interact(r, id, Sense::click());
    let selected = ui.data(|d| d.get_temp::<Id>(outliner_virtual_selection()) == Some(id));
    let p = ui.painter();
    let c = r.left_center() + vec2(72. + depth as f32 * 15., 0.);
    if selected {
        p.rect_filled(r, 0, SELECT);
    } else if response.hovered() {
        p.rect_filled(r, 0, HOVER);
    } else if folder_open.is_some() {
        p.rect_filled(r, 0, STRIP);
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
    label(&ui.painter_at(Rect::from_min_max(pos2(r.right() - 108., r.top()), r.max)), r.right_center() - vec2(104., 0.), kind, 11., MUTED);
    response
}

fn outliner_virtual_selection() -> Id {
    Id::new("outliner-virtual-selection")
}

fn sun_inspector_id() -> Id {
    Id::new("outliner-directional-light-inspector")
}

#[derive(Clone, Copy)]
enum EnvironmentDetails {
    World,
    Terrain,
    Sun,
}

fn actor_outliner_cells(ui: &mut Ui, r: Rect, actor: usize) -> [Response; 4] {
    let id = ui.id().with(("outliner-actor", actor));
    let cell = |low: f32, high: f32| Rect::from_min_max(
        pos2((r.left() + low).min(r.right()), r.top()),
        pos2((r.left() + high).min(r.right()), r.bottom()),
    );
    [ui.interact(cell(0., 22.), id.with("visibility"), Sense::click()),
     ui.interact(cell(22., 44.), id.with("favorite"), Sense::click()),
     ui.interact(cell(44., 66.), id.with("pin"), Sense::click()),
     ui.interact(cell(66., r.width()), id.with("label"), Sense::click())]
}

fn folder_row(
    ui: &mut Ui,
    name: &str,
    kind: &str,
    icon: Icon,
    depth: u32,
    default_open: bool,
    searching: bool,
) -> bool {
    folder_row_interaction(ui, name, kind, icon, depth, default_open, searching, false).0
}

fn folder_row_interaction(
    ui: &mut Ui, name: &str, kind: &str, icon: Icon, depth: u32,
    default_open: bool, searching: bool, selectable: bool,
) -> (bool, Option<Id>) {
    let id = ui.id().with(("outliner-folder", name));
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(default_open));
    let row = environment_row(ui, name, kind, icon, depth, Some(open || searching));
    let arrow = row.interact_pointer_pos().is_some_and(|p| p.x - row.rect.left() < 69. + depth as f32 * 15.);
    let select = selectable && row.clicked() && (!arrow || searching);
    if row.clicked() && !select && !searching {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    (open || searching, select.then_some(row.id))
}

fn matches_outliner(query: &str, name: &str, kind: &str) -> bool {
    let name = name.to_lowercase();
    let kind = kind.to_lowercase();
    query.split_whitespace().all(|part| name.contains(part) || kind.contains(part))
}

fn actor_kind(actor: &Object) -> &'static str {
    if let Some(volume) = actor.volume {
        volume.label()
    } else if actor.blueprint.is_some() {
        "Blueprint Actor"
    } else if actor.dynamic {
        "Rigid Body"
    } else {
        "Static Mesh"
    }
}

impl Editor {
    fn select_outliner_item(&mut self, ui: &Ui, actor: Option<usize>, row: Option<Id>) {
        self.doc.selected = actor;
        ui.data_mut(|d| {
            d.remove::<bool>(sun_inspector_id());
            if let Some(row) = row {
                d.insert_temp(outliner_virtual_selection(), row);
            } else {
                d.remove::<Id>(outliner_virtual_selection());
            }
        });
        self.workspace.world = actor.is_none();
        self.workspace.post_tab = false;
        self.workspace.show_details = true;
    }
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
        if self.doc.selected.is_some() {
            ui.data_mut(|d| {
                d.remove::<Id>(outliner_virtual_selection());
                d.remove::<bool>(sun_inspector_id());
            });
        }
        #[cfg(feature = "capture")]
        if ui.ctx().cumulative_pass_nr() == 0 && std::env::var_os("R3F_CAPTURE_SUN_INSPECTOR").is_some() {
            self.doc.selected = None;
            self.workspace.world = false;
            self.workspace.post_tab = false;
            ui.data_mut(|d| d.insert_temp(sun_inspector_id(), true));
        }
        #[cfg(feature = "capture")]
        if ui.ctx().cumulative_pass_nr() == 0 && std::env::var_os("R3F_CAPTURE_OUTLINER").is_some()
            && !self.doc.scene.objects.is_empty()
        {
            self.workspace.actor_pins.insert(0);
            self.workspace.actor_favorites.insert(0);
        }
        let r = strip(ui, 23., TITLE);
        let mut tabs = local(ui, r);
        tabs.spacing_mut().interact_size.y = 22.;
        if tab(&mut tabs, Icon::Outliner, "Outliner", 112., !self.workspace.layers) {
            self.workspace.layers = false;
        }
        if !self.workspace.layers && icon_button(&mut tabs, Icon::Close, "Close Outliner", MUTED) {
            self.workspace.show_tree = false;
        }
        if tab(&mut tabs, Icon::Layers, "Layers", 92., self.workspace.layers) {
            self.workspace.layers = true;
        }

        let r = strip(ui, 31., PANEL);
        let mut tools = local(ui, r.shrink2(vec2(5., 2.)));
        let filters = control(
            &mut tools, Icon::Filter, "", 22.,
            if self.workspace.filter == 0 { TEXT } else { BLUE }, PANEL,
        ).on_hover_text("Filter actors");
        popup(&tools, filters, |ui| {
            for (filter, name) in ["All Items", "Movable", "Static", "Visible", "Hidden", "Favorites", "Pinned", "Volumes"].iter().enumerate() {
                if ui.selectable_value(&mut self.workspace.filter, filter, *name).clicked() {
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
        search(&mut tools, &mut self.workspace.query, r.width() - 90.);
        if icon_button(&mut tools, Icon::Eye, "Unhide all actors in the viewport", TEXT) {
            self.workspace.hidden.clear();
        }
        let opts = control(&mut tools, Icon::Settings, "", 22., MUTED, PANEL);
        popup(&tools, opts, |ui| {
            ui.checkbox(&mut self.workspace.tree_collapsed, "Collapse level");
            if ui.button("Clear filters and search").clicked() {
                self.workspace.filter = 0;
                self.workspace.query.clear();
                ui.memory_mut(|m| m.close_popup());
            }
            if ui.add_enabled(
                !self.workspace.actor_favorites.is_empty() || !self.workspace.actor_pins.is_empty(),
                Button::new("Clear favorites and pins"),
            ).clicked() {
                self.workspace.clear_outliner_marks();
                ui.memory_mut(|m| m.close_popup());
            }
        });

        let r = strip(ui, 21., FIELD);
        let p = ui.painter();
        for (x, icon, description) in [
            (11., Icon::Eye, "Viewport visibility"),
            (33., Icon::Favorite, "Favorite"),
            (55., Icon::Pin, "Pin above the scene list"),
        ] {
            let center = r.left_center() + vec2(x, 0.);
            glyph(p, center, icon, MUTED);
            ui.interact(Rect::from_center_size(center, vec2(21., 20.)), ui.id().with(description), Sense::hover())
                .on_hover_text(description);
        }
        let type_boundary = r.right() - 109.;
        p.vline(type_boundary, r.y_range(), Stroke::new(1_f32, HOVER));
        label(p, r.left_center() + vec2(74., 0.), "Item Label", 11.5, TEXT);
        label(p, r.right_center() - vec2(104., 0.), "Type", 11.5, TEXT);

        let h = (ui.available_height() - 27.).max(22.);
        let query = self.workspace.query.trim().to_lowercase();
        let searching = !query.is_empty();
        let filtered = self.workspace.filter != 0;
        let indices: Vec<_> = self.doc.scene.objects.iter().enumerate()
            .filter(|(i, actor)| {
                let hidden = self.workspace.hidden.contains(i);
                let filter_match = match self.workspace.filter {
                    1 => actor.dynamic,
                    2 => !actor.dynamic,
                    3 => !hidden,
                    4 => hidden,
                    5 => self.workspace.actor_favorites.contains(i),
                    6 => self.workspace.actor_pins.contains(i),
                    7 => actor.volume.is_some(),
                    _ => true,
                };
                filter_match && matches_outliner(&query, &actor.name, actor_kind(actor))
            }).map(|(i, _)| i).collect();
        let remaining = ui.available_width();
        ui.allocate_ui_with_layout(vec2(remaining, h), Layout::top_down(Align::Min), |ui| {
            ui.set_min_height(h);
            ui.painter().rect_filled(ui.max_rect(), 0, STRIP);
            ScrollArea::vertical().id_salt("actor-rows").auto_shrink([false, false]).max_height(h).show(ui, |ui| {
                let level_id = ui.id().with("level");
                let level_selected = ui.data(|d| d.get_temp::<Id>(outliner_virtual_selection()) == Some(level_id));
                let r = strip(ui, 20., if level_selected { SELECT } else { BUTTON });
                let collapsed = self.workspace.tree_collapsed && !searching && !filtered;
                let center = r.left_center();
                glyph(ui.painter(), center + vec2(73., 0.),
                    if collapsed { Icon::Arrow } else { Icon::Down }, MUTED);
                glyph(ui.painter(), center + vec2(87., 0.), Icon::World, MUTED);
                let running = if self.sim.is_some() { "Play" } else { "Editor" };
                label(&ui.painter_at(Rect::from_min_max(r.min,r.max-vec2(109.,0.))),
                    center + vec2(100., 0.), &format!("{} ({running})", self.doc.scene.name), 11.5, TEXT);
                label(ui.painter(), r.right_center() - vec2(104., 0.), "World", 11.5, MUTED);
                let level_row = ui.interact(r, level_id, Sense::click());
                if level_row.clicked() {
                    let arrow = level_row.interact_pointer_pos().is_some_and(|p| p.x - r.left() < 81.);
                    if arrow && !searching && !filtered {
                        self.workspace.tree_collapsed = !collapsed;
                    } else {
                        self.select_outliner_item(ui, None, Some(level_id));
                    }
                }
                if collapsed { return; }

                let pinned: Vec<_> = indices.iter().copied().filter(|i| self.workspace.actor_pins.contains(i)).collect();
                if !pinned.is_empty() && folder_row(ui, "Pinned", "Folder", Icon::Folder, 1, true, searching || filtered) {
                    for &i in &pinned { self.actor_outliner_row(ui, q, i, 2); }
                }
                if !self.workspace.layers && !filtered { self.environment_tree(ui, q, &query); }
                if self.workspace.layers {
                    for (dynamic, name) in [(true, "Movable"), (false, "Static")] {
                        let rows: Vec<_> = indices.iter().copied().filter(|i| {
                            !pinned.contains(i) && self.doc.scene.objects[*i].dynamic == dynamic
                        }).collect();
                        if !rows.is_empty() && folder_row(ui, name, "Folder", Icon::Folder, 1, true, searching || filtered) {
                            for i in rows { self.actor_outliner_row(ui, q, i, 2); }
                        }
                    }
                } else {
                    for i in indices.iter().copied().filter(|i| !pinned.contains(i)) {
                        self.actor_outliner_row(ui, q, i, 1);
                    }
                }
                if indices.is_empty() && filtered {
                    ui.weak("No actors match these filters.");
                }
            });
        });
        let r = strip(ui, 27., FIELD);
        let total = self.doc.scene.objects.len();
        let active = self.sim.as_ref().map(|sim| (0..total).filter(|&i| !sim.is_destroyed(i)).count());
        let selected = self.doc.selected.is_some() as usize;
        let msg = if let Some(active) = active {
            format!("{total} actors ({active} active, {selected} selected)")
        } else if indices.len() != total {
            format!("{} of {total} actors ({selected} selected)", indices.len())
        } else {
            format!("{total} actors ({selected} selected)")
        };
        label(ui.painter(), r.left_center() + vec2(10., 0.), &msg, 11.5, TEXT);
    }

    fn actor_outliner_row(&mut self, ui: &mut Ui, q: &mut Option<Action>, i: usize, depth: u32) {
        let hidden = self.workspace.hidden.contains(&i);
        let favored = self.workspace.actor_favorites.contains(&i);
        let pinned = self.workspace.actor_pins.contains(&i);
        let selected = self.doc.selected == Some(i);
        let actor = &self.doc.scene.objects[i];
        let inspectable = actor.volume.is_none();
        let kind = actor_kind(actor);
        let name = &actor.name;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.), Sense::hover());
        let [eye, star, pin, res] = actor_outliner_cells(ui, r, i);
        let hovered = [&eye, &star, &pin, &res].iter().any(|cell| cell.hovered());
        let bg = if selected { SELECT } else if hovered { HOVER } else if i % 2 == 0 {
            PANEL
        } else { STRIP };
        ui.painter().rect_filled(r, 0, bg);
        let c = r.left_center();
        let clr = if hidden || self.sim.as_ref().is_some_and(|sim| sim.is_destroyed(i)) {
            MUTED.gamma_multiply(0.65)
        } else { TEXT };
        for (x, icon, active, on) in [
            (11., if hidden { Icon::Hidden } else { Icon::Eye }, hidden || selected, clr),
            (33., Icon::Favorite, favored, GOLD),
            (55., Icon::Pin, pinned, BLUE),
        ] {
            if hovered || active {
                glyph(ui.painter(), c + vec2(x, 0.), icon, if active { on } else { MUTED });
            }
        }
        let offset = 72. + depth as f32 * 15.;
        let icon = if actor.volume.is_some() { Icon::Grid } else if actor.blueprint.is_some() {
            Icon::Graph
        } else if actor.shape == Primitive::Box { Icon::Box } else { Icon::Sphere };
        glyph(ui.painter(), c + vec2(offset, 0.), icon, clr);
        label(&ui.painter_at(Rect::from_min_max(r.min, r.max - vec2(109., 0.))),
            c + vec2(offset + 14., 0.), name, 11.8, clr);
        label(&ui.painter_at(Rect::from_min_max(pos2(r.right() - 108., r.top()), r.max)),
            r.right_center() - vec2(104., 0.), kind, 11., MUTED);
        for (clicked, marks) in [
            (eye.clicked(), &mut self.workspace.hidden),
            (star.clicked(), &mut self.workspace.actor_favorites),
            (pin.clicked(), &mut self.workspace.actor_pins),
        ] {
            if clicked {
                if !marks.remove(&i) { marks.insert(i); }
            }
        }
        if res.clicked() || res.secondary_clicked() {
            self.select_outliner_item(ui, Some(i), None);
        }
        if res.double_clicked() {
            *q = Some(Action::Focus);
        }
        res.context_menu(|ui| {
            item(ui, q, "Focus Actor", Action::Focus, true);
            if inspectable {
                for (title, material) in [("Open Static Mesh Editor", false), ("Open Material Graph", true)] {
                    item_with_hint(ui, q, title, Action::InspectActor { index: i, material },
                        self.sim.is_none(), "Stop physics playback before editing this actor.");
                }
            }
            for (label, marks) in [
                (if favored { "Remove Favorite" } else { "Add Favorite" }, &mut self.workspace.actor_favorites),
                (if pinned { "Unpin Actor" } else { "Pin Actor" }, &mut self.workspace.actor_pins),
            ] {
                if ui.button(label).clicked() {
                    if !marks.remove(&i) { marks.insert(i); }
                    ui.close_menu();
                }
            }
            item(ui, q, "Duplicate", Action::Duplicate,
                self.sim.is_none() && self.doc.scene.objects.len() < LIMIT);
            item(ui, q, "Delete", Action::Delete, self.sim.is_none());
        });
    }

    fn environment_tree(&mut self, ui: &mut Ui, q: &mut Option<Action>, filter: &str) {
        let searching = !filter.is_empty();
        let mut frame = None;
        let mut select = None;
        if let Some(land) = &self.doc.scene.landscape {
            if let Some(distance) = land.hlod_distance {
                let group = matches_outliner(filter, "HLOD Foliage Proxies", "Folder");
                let tile_match = |x, z| matches_outliner(filter, &format!("Tile {x},{z}"), "Foliage LOD");
                let side = land.tile_count();
                let any_tile = (0..side).any(|z| (0..side).any(|x| tile_match(x,z)));
                if (group || any_tile)
                    && folder_row(ui, "HLOD", "Folder", Icon::Folder, 1, true, searching)
                    && folder_row(ui, "Foliage Proxies", "Folder", Icon::Folder, 2, false, searching)
                {
                    for z in 0..side {
                        for x in 0..side {
                            if !group && !tile_match(x,z) { continue; }
                            let center = land.tile_center(x, z);
                            let eye = self.camera.eye();
                            let far = glam::Vec2::new(eye.x-center.x,eye.z-center.z).length() > distance;
                            let tier = if far { "Foliage Proxy" } else { "Foliage Detail" };
                            let row = environment_row(ui, &format!("Foliage tile {x},{z}"), "Foliage LOD", Icon::Grid, 3, None)
                                .on_hover_text(format!("{tier}. Double-click to frame this tile. Only foliage detail changes with distance."));
                            if row.clicked() { select = Some((row.id, EnvironmentDetails::World)); }
                            if row.double_clicked() { frame = Some(center); }
                        }
                    }
                }
            }
        }

        let lights = [
            ("Directional Light", "Sun Settings", Icon::Sun),
            ("Height Haze", "Haze Settings", Icon::Haze),
            ("Sky Atmosphere", "Procedural Sky", Icon::Globe),
            ("Sky Fill", "Ambient Light", Icon::SkyFill),
            ("Procedural Clouds", "Sky Settings", Icon::Cloud),
        ];
        let group = matches_outliner(filter, "Lighting", "Folder");
        if (group || lights.iter().any(|(name, kind, _)| matches_outliner(filter, name, kind)))
            && folder_row(ui, "Lighting", "Folder", Icon::Folder, 1, true, searching)
        {
            for (name, kind, icon) in lights {
                if group || matches_outliner(filter, name, kind) {
                    let sun = name == "Directional Light";
                    let row = environment_row(ui, name, kind, icon, 2, None).on_hover_text(
                        if sun { "Rotate the sun, adjust intensity or show its disk" } else { "Open environment settings" });
                    if row.clicked() || row.secondary_clicked() {
                        select = Some((row.id, if sun { EnvironmentDetails::Sun } else { EnvironmentDetails::World }));
                    }
                }
            }
        }
        if let Some(land) = &self.doc.scene.landscape {
            let group = matches_outliner(filter, "Landscape", "Landscape");
            let manage = matches_outliner(filter, "Manage Landscape", "Terrain Settings");
            let tile_match = |x,z| matches_outliner(filter, &format!("Component {x},{z}"), "Landscape Tile");
            let side = land.tile_count();
            let any_tile = (0..side).any(|z| (0..side).any(|x| tile_match(x,z)));
            if group || manage || any_tile {
                let (open, root) = folder_row_interaction(ui, "Landscape", "Landscape", Icon::Landscape, 1, false, searching, true);
                if let Some(id) = root { select = Some((id, EnvironmentDetails::Terrain)); }
                if open {
                if group || manage {
                    let row = environment_row(ui, "Manage Landscape", "Terrain Settings", Icon::Settings, 2, None);
                    if row.clicked() { select = Some((row.id, EnvironmentDetails::Terrain)); }
                }
                for z in 0..side {
                    for x in 0..side {
                        if group || tile_match(x,z) {
                            let row = environment_row(ui, &format!("Component {x},{z}"),
                                "Landscape Tile", Icon::Landscape, 2, None).on_hover_text("Double-click to frame this component");
                            if row.clicked() { select = Some((row.id, EnvironmentDetails::Terrain)); }
                            if row.double_clicked() { frame = Some(land.tile_center(x,z)); }
                        }
                    }
                }
                }
            }
        }
        if let Some((id, inspector)) = select {
            self.select_outliner_item(ui, None, Some(id));
            match inspector {
                EnvironmentDetails::World => {}
                EnvironmentDetails::Terrain => *q = Some(Action::SelectWorkspace(2)),
                EnvironmentDetails::Sun => {
                    self.workspace.world = false;
                    ui.data_mut(|d| d.insert_temp(sun_inspector_id(), true));
                }
            }
        }
        if let Some(point) = frame { self.focus_terrain_chunk(point); }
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

    fn sun_details(&mut self, ui: &mut Ui, edit: bool) {
        ScrollArea::vertical().id_salt("directional_light_details").show(ui, |ui| {
            ui.add_space(5.);
            ui.horizontal(|ui| {
                ui.add_space(9.);
                ui.label(RichText::new("Directional Light").strong());
            });
            ui.weak("Rotate the light to move the sun. World position does not affect it.");
            ui.weak("Viewport shortcut: hold Ctrl+L and move the mouse over the viewport.");
            if self.shading != crate::render::Shading::Lit {
                ui.weak("Switch to Lit mode to see the sunlight.");
            }
            let light = &mut self.doc.scene.lighting;
            ui.add_enabled_ui(edit, |ui| {
                if header(ui, "Rotation", "") {
                    ui.push_id("sun_rotation", |ui| {
                        for (label, value, range) in [
                            ("Sun Azimuth", &mut light.sun_azimuth, -180. ..=180.),
                            ("Sun Elevation", &mut light.sun_elevation, -90. ..=90.),
                        ] {
                            prop(ui, label, |ui| {
                                ui.add(DragValue::new(value).range(range).speed(0.5).suffix("°"))
                                    .on_hover_text("Drag, or click the value to type an angle.");
                            });
                        }
                    });
                }
                if header(ui, "Light", "") {
                    prop(ui, "Sun Intensity", |ui| {
                        ui.add(DragValue::new(&mut light.sun_strength).range(0. ..=8.).speed(0.02).suffix("x"));
                    });
                    prop(ui, "Sun Disk", |ui| {
                        ui.checkbox(&mut light.sun_disk, "Show in sky");
                    });
                    prop(ui, "Sun Source Angle", |ui| {
                        ui.add(DragValue::new(&mut light.sun_source_angle_deg)
                            .range(0.1..=5.).speed(0.01).suffix("°"))
                            .on_hover_text("Larger angles soften distant shadow edges; nearby contact edges stay sharper.");
                    });
                }
                if ui.button("Reset Sun").clicked() {
                    let default = crate::stage::Lighting::default();
                    light.sun_azimuth = default.sun_azimuth;
                    light.sun_elevation = default.sun_elevation;
                    light.sun_strength = default.sun_strength;
                    light.sun_disk = default.sun_disk;
                    light.sun_source_angle_deg = default.sun_source_angle_deg;
                }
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

        if !self.workspace.world && self.doc.selected.is_none()
            && ui.data(|d| d.get_temp::<bool>(sun_inspector_id()) == Some(true))
        {
            self.sun_details(ui, edit);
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
                                ("Cloud Base (m)", &mut light.cloud_base_m, 45. ..=650.),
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
                                ui.add(DragValue::new(&mut light.sun_source_angle_deg)
                                    .range(0.1..=5.).speed(0.01).suffix("°"))
                                    .on_hover_text("Larger angles soften distant shadow edges; nearby contact edges stay sharper.");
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

#[cfg(test)]
mod outliner_tests {
    use super::*;
    #[test]
    fn marks_follow_surviving_actor_indices_after_delete() {
        let mut ws = Workspace::default();
        ws.actor_pins.extend([0, 2, 4]);
        ws.actor_favorites.extend([1, 2, 3]);
        ws.hidden.extend([2, 4]);
        ws.object_removed(2);
        assert_eq!(ws.actor_pins, [0, 3].into_iter().collect());
        assert_eq!(ws.actor_favorites, [1, 2].into_iter().collect());
        assert_eq!(ws.hidden, [3].into_iter().collect());
        ws.reset_scene();
        assert!(ws.actor_pins.is_empty() && ws.actor_favorites.is_empty() && ws.hidden.is_empty());
    }

    #[test]
    fn search_combines_label_and_type() {
        assert!(matches_outliner("player mesh", "Player Start Marker", "Static Mesh"));
        assert!(matches_outliner("1,2 tile", "Component 1,2", "Landscape Tile"));
        assert!(!matches_outliner("player audio", "Player Start Marker", "Static Mesh"));
    }

    #[test]
    fn actor_cells_receive_real_egui_clicks_without_stealing_selection() {
        let ctx = Context::default();
        let run = |events| {
            let mut clicks = [false; 4];
            let _ = ctx.run(RawInput { events, ..Default::default() }, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(300., 20.), Sense::hover());
                    clicks = actor_outliner_cells(ui, r, 0).map(|res| res.clicked());
                });
            });
            clicks
        };
        run(vec![]);
        for (idx, x) in [11., 33., 55., 130.].into_iter().enumerate() {
            let pos = pos2(x + 8., 18.);
            let event = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            run(vec![Event::PointerMoved(pos)]);
            assert_eq!(run(vec![event(true)]), [false; 4]);
            let mut expected = [false; 4];
            expected[idx] = true;
            assert_eq!(run(vec![event(false)]), expected);
        }
    }
}

use super::*;

fn parse_command(command: &str) -> Option<Action> {
    use Action::*;
    Some(match command.trim().to_ascii_lowercase().as_str() {
        "play" | "pause" => Play,
        "stop" => Stop,
        "step" => Step,
        "home" => Home,
        "focus" => Focus,
        "grid" => Grid,
        "lit" => Shade(Shading::Lit),
        "unlit" => Shade(Shading::Unlit),
        "wireframe" => Shade(Shading::Wireframe),
        "normals" => Shade(Shading::Normals),
        "add cube" | "add box" => Add(Primitive::Box),
        "add sphere" => Add(Primitive::Sphere),
        "undo" => Undo,
        "redo" => Redo,
        "save" => Save,
        "open" => Open,
        "duplicate" => Duplicate,
        _ => return None,
    })
}

impl Editor {
    pub(super) fn footer(&mut self, ctx: &Context, q: &mut Option<Action>) {
        TopBottomPanel::bottom("status")
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(4, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = 22.;
                    ui.spacing_mut().item_spacing.x = 1.;
                    for (ico, title, kind, w) in [
                        (Icon::Content, "Content Drawer", Tray::Content, 128.),
                        (Icon::Log, "Output Log", Tray::Log, 95.),
                    ] {
                        if control(
                            ui,
                            ico,
                            title,
                            w,
                            TEXT,
                            if self.workspace.tray == kind {
                                SELECT
                            } else {
                                PANEL
                            },
                        )
                        .clicked()
                        {
                            self.workspace.toggle(kind);
                        }
                        divide(ui);
                    }
                    if control(ui, Icon::Cmd, "Cmd", 53., TEXT, PANEL)
                        .on_hover_text("Command list")
                        .clicked()
                    {
                        self.workspace.toggle(Tray::Help);
                    }
                    let width = (ui.available_width() - 430.).clamp(150., 320.);
                    let field = ui.add_sized(
                        [width, 19.],
                        TextEdit::singleline(&mut self.workspace.console)
                            .hint_text("Enter Console Command")
                            .font(TextStyle::Monospace)
                            .margin(vec2(6., 2.)),
                    );
                    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        let command = std::mem::take(&mut self.workspace.console);
                        if let Some(action) = parse_command(&command) {
                            *q = Some(action);
                        } else {
                            self.workspace.log(format!("Unknown command  {command}"));
                            self.workspace.tray = Tray::Help;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if control(ui, Icon::None, "Help", 47., TEXT, PANEL).clicked() {
                            self.workspace.toggle(Tray::Help);
                        }
                        divide(ui);
                        let dirty = self.dirty();
                        if control(
                            ui,
                            if dirty { Icon::Save } else { Icon::Check },
                            if dirty { "1 Unsaved" } else { "All Saved" },
                            98.,
                            if dirty { TEXT } else { GREEN },
                            PANEL,
                        )
                        .on_hover_text("Save Level")
                        .clicked()
                            && self.sim.is_none()
                        {
                            *q = Some(Action::Save);
                        }
                        divide(ui);
                        ui.label(RichText::new("Rapier  60 Hz").color(MUTED));
                        divide(ui);
                        if control(
                            ui,
                            Icon::Graph,
                            "Diagnostics",
                            105.,
                            TEXT,
                            if self.workspace.tray == Tray::Diagnostics {
                                SELECT
                            } else {
                                PANEL
                            },
                        )
                        .clicked()
                        {
                            self.workspace.toggle(Tray::Diagnostics);
                        }
                    });
                });
            });
    }

    pub(super) fn tray(&mut self, ctx: &Context, q: &mut Option<Action>) {
        let tray = self.workspace.tray;
        if tray == Tray::Closed {
            return;
        }
        TopBottomPanel::bottom("drawer").frame(Frame::NONE.fill(STRIP).inner_margin(6))
            .resizable(true).default_height(177.).height_range(105.0..=(ctx.screen_rect().height()*0.38))
            .show(ctx,|ui|{
                ui.horizontal(|ui|{
                    ui.strong(match tray {Tray::Content=>"Content Drawer",Tray::Log=>"Output Log",Tray::Help=>"Keyboard Shortcuts",_=>"Diagnostics"});
                    if tray==Tray::Content{
                        divide(ui);ui.label("Content   /   Basic");divide(ui);
                        search(ui,&mut self.workspace.assets_query,194.);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                        if icon_button(ui,Icon::Close,"Close drawer  ·  Esc",TEXT){self.workspace.tray=Tray::Closed;}
                        if tray==Tray::Log && ui.button("Clear").clicked(){self.workspace.log.clear();}
                    });
                });
                ui.separator();
                ScrollArea::vertical().id_salt("tray-scroll").stick_to_bottom(tray==Tray::Log).show(ui,|ui|{
                    match tray{
                        Tray::Content=>ui.horizontal_wrapped(|ui|{
                            let filter=self.workspace.assets_query.to_lowercase();
                            let room=self.doc.scene.objects.len()<LIMIT;
                            for (name,kind,icon,act,enabled) in [
                                ("Cube","Static Mesh",Icon::Box,Action::Add(Primitive::Box),room),
                                ("Sphere","Static Mesh",Icon::Sphere,Action::Add(Primitive::Sphere),room),
                                ("Drop Yard","Level",Icon::World,Action::Sample,true),
                                ("Motion Lab","Level",Icon::World,Action::MotionLab,true),
                                ("Landscape Lab","Level",Icon::World,Action::LandscapeLab,true),
                                ("Animation Lab","Level",Icon::World,Action::AnimationLab,true),
                                ("Open Level","JSON",Icon::Folder,Action::Open,true)]{
                                if !name.to_lowercase().contains(&filter){continue;}
                                let (r,res)=ui.allocate_exact_size(vec2(94.,108.),Sense::click());
                                let p=ui.painter();
                                p.rect_filled(r,2,if res.hovered(){SELECT}else{FIELD});
                                let c=r.center_top()+vec2(0.,35.);
                                p.rect_filled(Rect::from_center_size(c,vec2(92.,68.)),1,TITLE);
                                let tint=if kind=="Static Mesh"{BLUE}else{GOLD};
                                if icon==Icon::Sphere{
                                    for n in 0..22 {
                                        let offset=n as f32*0.32;
                                        p.circle_filled(c-vec2(offset,offset),22.-n as f32,Color32::from_gray(98+n*6));
                                    }
                                }else if icon==Icon::Box{
                                    for (points,lum) in [([(-21.,-10.),(0.,-21.),(21.,-10.),(0.,0.)],205),([(-21.,-10.),(0.,0.),(0.,22.),(-21.,11.)],158),([(21.,-10.),(0.,0.),(0.,22.),(21.,11.)],100)]{
                                        p.add(Shape::convex_polygon(points.map(|(x,y)|c+vec2(x,y)).to_vec(),Color32::from_gray(lum),Stroke::NONE));
                                    }
                                }else{glyph(p,c,icon,tint);}
                                p.hline(r.x_range(),c.y+34.,Stroke::new(2_f32,tint));
                                label(p,r.left_bottom()+vec2(5.,-27.),name,12.,TEXT);
                                label(p,r.left_bottom()+vec2(5.,-11.),kind,11.,MUTED);
                                if res.clicked()&&enabled&&self.sim.is_none(){*q=Some(act);self.workspace.tray=Tray::Closed;}
                            }
                        }).inner,
                        Tray::Log=>for msg in &self.workspace.log {ui.monospace(msg);},
                        Tray::Diagnostics=>{
                            ui.label(format!("R3F Engine {}     •     Native OpenGL    •    Rapier 60 Hz",env!("CARGO_PKG_VERSION")));
                            ui.label(format!("{} actors     •     {} dynamic     •     {} hidden",self.doc.scene.objects.len(),self.doc.scene.objects.iter().filter(|o|o.dynamic).count(),self.workspace.hidden.len()));
                            if let Some(sim) = &self.sim {
                                ui.label(format!("{} contact starts | {} signals active", sim.contact_starts, sim.active_signals()));
                                for event in sim.recent_contacts.iter().rev().take(12) {
                                    let objects = &self.doc.scene.objects;
                                    ui.monospace(format!("{:>5} | {} | {} / {}",event.tick,
                                        if event.began { "BEGIN" } else { "END  " },
                                        objects.get(event.a).map_or("Landscape", |o| o.name.as_str()),
                                        objects.get(event.b).map_or("Landscape", |o| o.name.as_str())));
                                }
                            }
                            ui.label(self.doc.scene.validate().map_or_else(|s|s,|_|"Scene validation passed".to_owned()));
                            ui.label(self.path.as_ref().map_or_else(||"In-memory level".to_owned(),|p|p.display().to_string()));
                        },
                        Tray::Help=>{
                            ui.label("Q  Select      W  Move      E  Rotate      R  Scale      F  Focus      G  Grid      Home  Reset view");
                            ui.label("Drag to orbit     •     Middle drag to pan     •     Scroll to zoom     •     Drag a colored handle to transform");
                            ui.label("Space  Play / Pause      Esc  Stop or close drawer      F11  Immersive      Ctrl+Space  Content Drawer");
                            ui.label("Ctrl+S  Save      Ctrl+Shift+S  Save as      Ctrl+D  Duplicate      Delete  Remove      Ctrl+Z / Y  Undo / Redo");
                            ui.label("Commands     play, pause, step, stop, home, grid, focus, add cube, add sphere, duplicate, lit, wireframe, unlit, normals, save, open, undo, redo");
                        },
                        Tray::Closed=>{}
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_only_editor_commands() {
        assert!(matches!(
            parse_command("  Add Sphere "),
            Some(Action::Add(Primitive::Sphere))
        ));
        assert!(parse_command("unrecognized").is_none());
    }
}

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod blueprint;
mod camera;
mod camera_track;
mod content_merge;
mod dope;
mod editor;
mod landscape;
mod material;
mod mesh_ops;
mod fracture_mesh;
mod physics;
mod projects;
mod render;
mod rig;
mod scene;
mod spatial;
mod stage;
mod terrain_io;
mod ui;
mod viewport;
mod weather;
mod volumes;

const SPLASH_SIZE: [f32; 2] = [720., 372.];
const PROJECT_HUB_SIZE: [f32; 2] = [1120., 690.];

fn main() {
    let new_project = std::env::args_os().nth(1).is_some_and(|arg| arg == "--new-project");
    let startup = new_project || (std::env::args_os().len() == 1 && std::env::var_os("R3F_CAPTURE").is_none());
    let options = eframe::NativeOptions {
        centered: startup,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")).unwrap(),
            )
            .with_inner_size(if startup {
                SPLASH_SIZE
            } else {
                [1440., 900.]
            })
            .with_decorations(false)
            .with_maximized(!startup)
            .with_resizable(!startup)
            .with_min_inner_size(if startup { SPLASH_SIZE } else { [980., 640.] }),
        depth_buffer: 24,
        multisampling: 4,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let (mut play, mut immersive, mut path) = (false, false, None);
    let mut shading = render::Shading::Lit;
    let (mut shot_camera, mut preview_frame, mut animation_lab) = (false, None, false);
    let mut projection = camera::Projection::Perspective;
    let mut game_view = false;
    let mut basic_template = false;
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            Some("--play") => play = true,
            Some("--immersive") => immersive = true,
            Some("--game-view") => game_view = true,
            Some("--basic-template") => basic_template = true,
            Some("--shot-camera") => shot_camera = true,
            Some("--animation-lab") => animation_lab = true,
            Some(value) if value.starts_with("--preview-frame=") => {
                preview_frame = value["--preview-frame=".len()..]
                    .parse::<u32>()
                    .ok()
                    .filter(|frame| *frame <= stage::MAX_FRAME);
            }
            Some("--wireframe") => shading = render::Shading::Wireframe,
            Some(value) if value.starts_with("--view=") => {
                if let Some(mode) = camera::Projection::ALL
                    .into_iter()
                    .find(|p| p.label().eq_ignore_ascii_case(&value["--view=".len()..]))
                {
                    projection = mode;
                }
            }
            _ => path = Some(std::path::PathBuf::from(arg)),
        }
    }
    if let Err(e) = eframe::run_native(
        "R3F Engine",
        options,
        Box::new(move |cc| {
            ui::theme(&cc.egui_ctx);
            let gl = cc.gl.as_ref().ok_or("OpenGL context missing")?;
            if startup {
                return Ok(Box::new(Startup {
                    gl: gl.clone(),
                    new_project,
                    stage: StartupStage::Splash(false),
                    shown_at: std::time::Instant::now(),
                }));
            }
            let renderer = unsafe { render::Renderer::new(gl)? };
            let path = path.as_deref().map(projects::scene_path);
            let lab = animation_lab && path.is_none();
            let mut editor = editor::Editor::new(renderer, path);
            if lab {
                editor.load_animation_lab();
            } else if basic_template {
                editor.load_basic_template();
            }
            editor.immersive = immersive;
            editor.camera.projection = projection;
            if game_view {
                editor.workspace.game_view = true;
            }
            editor.shading = shading;
            if play {
                #[allow(unused_mut)]
                let mut sim = physics::Simulation::new(&editor.doc.scene);
                #[cfg(feature = "capture")]
                if let Ok(ticks) = std::env::var("R3F_CAPTURE_TICK") {
                    if let Ok(ticks) = ticks.parse::<u32>() {
                        for _ in 0..ticks.min(216_000) {
                            sim.tick();
                        }
                        sim.paused = true;
                        eprintln!(
                            "capture tick={} contact_starts={} active_signals={}",
                            sim.ticks,
                            sim.contact_starts,
                            sim.active_signals()
                        );
                    }
                }
                editor.sim = Some(sim);
            } else {
                if shot_camera {
                    if let Some(camera) = editor.doc.scene.shot_camera {
                        editor.free_camera = Some(editor.camera);
                        editor.camera = camera.into();
                    }
                }
                if let Some(frame) = preview_frame {
                    editor.timeline_open = true;
                    editor.dope.preview_shot = shot_camera || lab;
                    editor.animation_frame = frame as f32;
                    editor.animation_preview = true;
                }
            }
            Ok(Box::new(editor))
        }),
    ) {
        eprintln!("{e}");
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("R3F Engine")
            .set_description(e.to_string())
            .show();
        std::process::exit(1);
    }
}

struct Startup {
    new_project: bool,
    gl: std::sync::Arc<eframe::glow::Context>,
    stage: StartupStage,
    shown_at: std::time::Instant,
}

enum StartupStage {
    Splash(bool),
    Manager(render::Renderer, Box<projects::Manager>),
    Editor(Box<editor::Editor>),
    LoadingProjects(render::Renderer, bool),
    Failed(String),
}

impl eframe::App for Startup {
    fn update(&mut self, ctx: &eframe::egui::Context, frame: &mut eframe::Frame) {
        use eframe::egui;
        #[cfg(feature = "capture")]
        if let Some(path) = std::env::var_os("R3F_STARTUP_CAPTURE") {
            use eframe::icon_data::IconDataExt;
            let splash = std::env::var_os("R3F_STARTUP_CAPTURE_SPLASH").is_some();
            ctx.request_repaint();
            let ready = if splash {
                ctx.cumulative_pass_nr() == 4
            } else {
                matches!(self.stage, StartupStage::Manager(..))
                    && ctx.input(|i| i.screen_rect().width() >= 850.)
                    && !ctx.data(|d| d.get_temp::<bool>(egui::Id::new("startup_qa_requested"))).unwrap_or(false)
            };
            if ready {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("startup_qa_requested"), true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                let icon = egui::IconData {
                    rgba: image.as_raw().to_vec(),
                    width: image.width() as u32,
                    height: image.height() as u32,
                };
                std::fs::write(path, icon.to_png_bytes().unwrap()).unwrap();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            if splash {
                startup_splash(ctx, "Preparing viewport shaders…", 0.4);
                return;
            }
        }
        match &mut self.stage {
            StartupStage::Splash(painted) => {
                startup_splash(ctx, "Preparing viewport shaders…", 0.40);
                if *painted {
                    self.stage = match unsafe { render::Renderer::new(&self.gl) } {
                        Ok(renderer) => StartupStage::LoadingProjects(renderer, false),
                        Err(e) => StartupStage::Failed(e.to_string()),
                    };
                } else {
                    *painted = true;
                }
                ctx.request_repaint();
            }
            StartupStage::LoadingProjects(_, shown) => {
                startup_splash(ctx, "Reading recent projects…", 0.82);
                if *shown {
                    let minimum = std::time::Duration::from_millis(650);
                    if let Some(wait) = minimum.checked_sub(self.shown_at.elapsed()) {
                        ctx.request_repaint_after(wait);
                        return;
                    }
                    let next = StartupStage::Splash(false);
                    if let StartupStage::LoadingProjects(renderer, _) =
                        std::mem::replace(&mut self.stage, next)
                    {
                        let hub = egui::Vec2::from(PROJECT_HUB_SIZE);
                        if let Some(old) = ctx.input(|i| i.viewport().outer_rect) {
                            // Keep the same monitor and visual center as the compact splash.
                            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(
                                (old.center() - hub * 0.5).max(old.min - egui::vec2(old.width() * 0.5, old.height() * 0.5)),
                            ));
                        }
                        ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(850., 565.)));
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(hub));
                        ctx.data_mut(|data| data.remove::<egui::TextureHandle>(egui::Id::new("r3f-startup-portrait")));
                        self.stage =
                            StartupStage::Manager(renderer, Box::new(if self.new_project {
                                projects::Manager::new_project()
                            } else {
                                projects::Manager::new()
                            }));
                    }
                } else {
                    *shown = true;
                }
                ctx.request_repaint();
            }
            StartupStage::Manager(_, manager) => {
                if let Some(path) = manager.show(ctx) {
                    let old = std::mem::replace(&mut self.stage, StartupStage::Splash(false));
                    if let StartupStage::Manager(renderer, _) = old {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                        self.stage = StartupStage::Editor(Box::new(editor::Editor::new(
                            renderer,
                            Some(path),
                        )));
                        ctx.request_repaint();
                    }
                }
            }
            StartupStage::Editor(editor) => editor.update(ctx, frame),
            StartupStage::Failed(message) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.heading("R3F Engine could not start");
                    ui.label(message.as_str());
                    if ui.button("Close").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            }
        }
    }
}

fn startup_splash(ctx: &eframe::egui::Context, stage: &str, progress: f32) {
    use eframe::egui::{self, *};
    let id = Id::new("r3f-startup-portrait");
    let existing = ctx.data_mut(|data| data.get_temp::<TextureHandle>(id));
    let art = existing.unwrap_or_else(|| {
        let asset = eframe::icon_data::from_png_bytes(include_bytes!("../assets/startup-portrait.png"))
            .expect("Embedded startup portrait must be a valid PNG");
        let handle = ctx.load_texture(
            "R3F startup portrait",
            ColorImage::from_rgba_unmultiplied([asset.width as usize, asset.height as usize], &asset.rgba),
            TextureOptions::LINEAR,
        );
        ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
        handle
    });
    CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::from_gray(22)))
        .show(ctx, |ui| {
            let bounds = ui.max_rect();
            let accent = Color32::from_rgb(50, 164, 255);
            let art_rect = Rect::from_min_size(bounds.min, vec2(bounds.height() * 9. / 16., bounds.height()));
            let painter = ui.painter();
            painter.image(
                art.id(),
                art_rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            painter.line_segment(
                [art_rect.right_top(), art_rect.right_bottom()],
                Stroke::new(1.0_f32, Color32::from_gray(52)),
            );
            let left = art_rect.right() + 35.;
            let right = bounds.right() - 36.;
            let label = |x, y, align, text, size, color, mono| {
                painter.text(pos2(x, y), align, text, if mono { FontId::monospace(size) }
                else { FontId::proportional(size) }, color);
            };
            label(left, bounds.top()+45., Align2::LEFT_TOP,
                "R3F  /  NATIVE EDITOR", 12., accent, true);
            label(left, bounds.top()+90., Align2::LEFT_TOP,
                "R3F Engine", 47., Color32::from_gray(245), false);
            label(left, bounds.top()+158., Align2::LEFT_TOP,
                "Animation, physics, and world building", 16., Color32::from_gray(168), false);
            painter.line_segment(
                [pos2(left, bounds.bottom()-103.), pos2(right, bounds.bottom()-103.)],
                Stroke::new(1.0_f32, Color32::from_gray(48)),
            );
            label(left, bounds.bottom()-75., Align2::LEFT_TOP,
                stage, 14., Color32::from_gray(217), false);
            label(right, bounds.bottom()-73., Align2::RIGHT_TOP,
                concat!("v", env!("CARGO_PKG_VERSION")), 12., Color32::from_gray(157), true);
            let track = Rect::from_min_max(
                pos2(left, bounds.bottom()-44.), pos2(right, bounds.bottom()-40.),
            );
            painter.rect_filled(track, 2, Color32::from_gray(51));
            painter.rect_filled(
                Rect::from_min_size(track.min, vec2(track.width() * progress.clamp(0., 1.), track.height())),
                2, accent,
            );
            painter.rect_stroke(bounds.shrink(0.5), 0, Stroke::new(1.0_f32, Color32::from_gray(57)), StrokeKind::Inside);
        });
}

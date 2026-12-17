#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod camera;
mod camera_track;
mod dope;
mod editor;
mod landscape;
mod mesh_ops;
mod physics;
mod render;
mod rig;
mod scene;
mod stage;
mod ui;
mod viewport;

fn main() {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")).unwrap(),
            )
            .with_inner_size([1440., 900.])
            .with_decorations(false)
            .with_maximized(true)
            .with_min_inner_size([980., 640.]),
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
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            Some("--play") => play = true,
            Some("--immersive") => immersive = true,
            Some("--game-view") => game_view = true,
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
            let renderer = unsafe { render::Renderer::new(gl)? };
            let lab = animation_lab && path.is_none();
            let mut editor = editor::Editor::new(renderer, path);
            if lab {
                editor.load_animation_lab();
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

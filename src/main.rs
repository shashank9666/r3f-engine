#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod camera;
mod editor;
mod physics;
mod render;
mod scene;
mod ui;
mod viewport;

fn main() {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")).unwrap(),
            )
            .with_inner_size([1440., 900.])
            .with_min_inner_size([980., 640.]),
        depth_buffer: 24,
        multisampling: 4,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let mut args = std::env::args_os().skip(1).peekable();
    let play = args.peek().is_some_and(|v| v == "--play");
    if play {
        args.next();
    }
    let path = args.next().map(std::path::PathBuf::from);
    if let Err(e) = eframe::run_native(
        "R3F Engine",
        options,
        Box::new(move |cc| {
            ui::theme(&cc.egui_ctx);
            let gl = cc.gl.as_ref().ok_or("OpenGL context missing")?;
            let renderer = unsafe { render::Renderer::new(gl)? };
            let mut editor = editor::Editor::new(renderer, path);
            if play {
                editor.sim = Some(physics::Simulation::new(&editor.doc.scene));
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

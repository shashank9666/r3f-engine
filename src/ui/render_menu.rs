use super::*;
use crate::{
    camera::Camera,
    render::{Item, View},
    scene::Scene,
    stage::MAX_FRAME,
};
use eframe::egui;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    ShotSequence,
    ViewSequence,
    ViewStill,
    ShotStill,
}
impl Source {
    const ALL: [Self; 4] = [
        Self::ShotSequence,
        Self::ViewSequence,
        Self::ViewStill,
        Self::ShotStill,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::ShotSequence => "Current Sequence",
            Self::ViewSequence => "Use Viewport Camera in Sequence",
            Self::ViewStill => "Current Viewport (Still)",
            Self::ShotStill => "Shot Camera (Still)",
        }
    }
    fn sequence(self) -> bool {
        matches!(self, Self::ShotSequence | Self::ViewSequence)
    }
    fn shot(self) -> bool {
        matches!(self, Self::ShotSequence | Self::ShotStill)
    }
}

struct Job {
    scene: Scene,
    landscape: Option<Arc<crate::landscape::LandscapeMesh>>,
    hidden: HashSet<usize>,
    source: Source,
    camera: Camera,
    shading: Shading,
    post: bool,
    next: u32,
    first: u32,
    end: u32,
    size: [u32; 2],
    output: PathBuf,
    still_frame: Option<f32>,
    stop_after_frame: bool,
    encode_mp4: bool,
}

impl Job {
    fn view(&self) -> View {
        let preview = if self.source.sequence() {
            Some(self.next as f32)
        } else {
            self.still_frame
        };
        let camera = if self.source.shot() {
            self.scene
                .camera_at(preview.unwrap_or(0.))
                .map(Camera::from)
                .unwrap_or(self.camera)
        } else {
            self.camera
        };
        let mut lighting = self.scene.lighting;
        let (post, range) = if camera.projection == crate::camera::Projection::Perspective {
            crate::spatial::settings_at(&self.scene.objects, camera.eye(), lighting.post)
        } else {
            (lighting.post, None)
        };
        lighting.post = post;
        // Continuous preview camera history isn't an offline shutter model.
        lighting.post.motion_blur = 0.;
        let mut items: Vec<_> = self
            .scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, o)| !self.hidden.contains(index) && o.volume.is_none())
            .filter_map(|(_, o)| {
                let model = o.model_at(preview);
                crate::spatial::in_range(camera.eye(), model, range).then(|| Item {
                    model,
                    color: o.color,
                    shape: o.shape,
                    selected: false,
                    surface: o.material_surface(),
                    fracture_mesh: o.fracture_mesh.clone(),
                })
            })
            .collect();
        if let Some(rig) = &self.scene.rig {
            items.extend(rig.evaluate(preview).into_iter().map(|joint| Item {
                model: joint.model,
                color: joint.color,
                shape: Primitive::Box,
                selected: false,
                surface: None,
                fracture_mesh: None,
            }));
        }
        let weather_time = preview.unwrap_or(0.) / 24.;
        View {
            weather_time,
            cloud_advection: lighting.weather.wind().map(|speed| speed * weather_time),
            camera,
            items,
            grid: false,
            terrain_components: false,
            shading: self.shading,
            lighting,
            show_post: self.post,
            landscape: self.landscape.clone(),
        }
    }
    fn frame_path(&self) -> PathBuf {
        self.output.join(if self.source.sequence() {
            format!("frame_{:05}.png", self.next)
        } else {
            "still.png".into()
        })
    }
    fn progress(&self) -> String {
        format!(
            "{}/{}  ·  {}",
            self.next - self.first,
            self.end - self.first + 1,
            self.source.label()
        )
    }
}

type Complete = Arc<Mutex<Option<Result<PathBuf, String>>>>;

pub(super) struct Queue {
    source: Source,
    dimensions: [u32; 2],
    range: [u32; 2],
    full_range: bool,
    use_viewport_look: bool,
    settings_first: bool,
    show: bool,
    output: Option<PathBuf>,
    pending: VecDeque<Job>,
    running: Option<Job>,
    complete: Option<Complete>,
    encoder: Option<Complete>,
    encode_mp4: bool,
    last: Option<PathBuf>,
    status: String,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            source: Source::ViewStill,
            dimensions: [1920, 1080],
            range: [0, 120],
            full_range: true,
            use_viewport_look: false,
            settings_first: false,
            show: false,
            output: None,
            pending: VecDeque::new(),
            running: None,
            complete: None,
            encoder: None,
            encode_mp4: false,
            last: None,
            status: String::new(),
        }
    }
}

impl Editor {
    fn render_root(&self) -> PathBuf {
        self.workspace
            .render_queue
            .output
            .clone()
            .unwrap_or_else(|| {
                self.path
                    .as_deref()
                    .and_then(Path::parent)
                    .filter(|p| !p.as_os_str().is_empty())
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| {
                        std::env::var_os("USERPROFILE")
                            .or_else(|| std::env::var_os("HOME"))
                            .map(PathBuf::from)
                            .unwrap_or_else(std::env::temp_dir)
                            .join("R3F Projects")
                    })
                    .join("Renders")
            })
    }

    pub(super) fn render_toolbar(&mut self, ui: &mut Ui) {
        let button =
            control(ui, Icon::Camera, "", 36., TEXT, PANEL).on_hover_text("Render movie or still");
        glyph(
            ui.painter(),
            button.rect.right_center() - vec2(4., 0.),
            Icon::Down,
            MUTED,
        );
        popup(ui, button, |ui| {
            ui.set_min_width(285.);
            let id = ui.id().with("render-menu-search");
            let mut search = ui.data_mut(|d| d.get_temp::<String>(id).unwrap_or_default());
            ui.add(
                TextEdit::singleline(&mut search)
                    .hint_text("Search render actions...")
                    .desired_width(271.),
            );
            ui.data_mut(|d| d.insert_temp(id, search.clone()));
            let query = search.trim().to_lowercase();
            let show = |name: &str| {
                query
                    .split_whitespace()
                    .all(|word| name.to_lowercase().contains(word))
            };
            if show("Movie Render Queue") && ui.button("Movie Render Queue").clicked() {
                self.workspace.render_queue.show = true;
                ui.memory_mut(|m| m.close_popup());
            }
            if query.is_empty() || Source::ALL.iter().any(|source| show(source.label())) {
                ui.separator();
                ui.strong("Quick Render");
            }
            for source in Source::ALL
                .into_iter()
                .filter(|source| show(source.label()))
            {
                let usable = !source.shot() || self.doc.scene.camera_at(0.).is_some();
                if ui
                    .add_enabled(usable, Button::new(source.label()))
                    .on_disabled_hover_text("Save or key a Shot Camera first")
                    .clicked()
                {
                    self.workspace.render_queue.source = source;
                    if self.workspace.render_queue.settings_first {
                        self.workspace.render_queue.show = true;
                    } else {
                        self.queue_render(source);
                    }
                    ui.memory_mut(|m| m.close_popup());
                }
            }
            ui.separator();
            if show("Open Last Render")
                && ui
                    .add_enabled(
                        self.workspace.render_queue.last.is_some(),
                        Button::new("Open Last Render"),
                    )
                    .clicked()
            {
                if let Some(path) = self.workspace.render_queue.last.clone() {
                    self.open_render_path(&path);
                }
            }
            if show("Open Output Directory") && ui.button("Open Output Directory").clicked() {
                let path = self.render_root();
                self.open_render_folder(&path);
            }
            if show("Show Settings Before Quick Render") {
                ui.checkbox(
                    &mut self.workspace.render_queue.settings_first,
                    "Show Settings Before Quick Render",
                );
            }
            if show("Quick Render Settings") && ui.button("Quick Render Settings").clicked() {
                self.workspace.render_queue.show = true;
                ui.memory_mut(|m| m.close_popup());
            }
            let status = &self.workspace.render_queue.status;
            if !status.is_empty() {
                ui.small(status);
            }
        });
    }

    fn queue_render(&mut self, source: Source) {
        let config = &self.workspace.render_queue;
        if config.pending.len() >= 8 {
            self.workspace.render_queue.status = "Queue limit is eight waiting jobs.".into();
            return;
        }
        if source.shot() && self.doc.scene.camera_at(0.).is_none() {
            self.workspace.render_queue.status = "Save or key a Shot Camera first.".into();
            return;
        }
        if !source.sequence() && self.sim.is_some() {
            self.workspace.render_queue.status = "Stop simulation before rendering a still.".into();
            return;
        }
        let [first, end] = if !source.sequence() {
            [0, 0]
        } else if config.full_range {
            [0, self.animation_end()]
        } else {
            config.range
        };
        if end < first || end > MAX_FRAME {
            self.workspace.render_queue.status = "Invalid frame range.".into();
            return;
        }
        let size = config.dimensions;
        let encode_mp4 = config.encode_mp4 && source.sequence();
        let (shading, post) = if config.use_viewport_look {
            (self.shading, self.workspace.show_post)
        } else {
            (Shading::Lit, true)
        };
        let camera = self
            .preview_frame()
            .filter(|_| self.dope.preview_shot)
            .and_then(|frame| self.doc.scene.camera_at(frame))
            .map(Camera::from)
            .unwrap_or(self.camera);
        let root = self.render_root();
        let output = std::fs::create_dir_all(&root).and_then(|_| {
            tempfile::Builder::new()
                .prefix("r3f-render-")
                .tempdir_in(&root)
                .map(|dir| dir.keep())
        });
        let output = match output {
            Ok(path) => path,
            Err(error) => {
                self.report_render(format!("Couldn't create output folder: {error}"));
                return;
            }
        };
        let job = Job {
            scene: self.doc.scene.clone(),
            landscape: self.landscape_mesh(),
            hidden: self.workspace.hidden.clone(),
            source,
            camera,
            shading,
            post,
            first,
            end,
            next: first,
            size,
            output,
            still_frame: self.preview_frame(),
            stop_after_frame: false,
            encode_mp4,
        };
        self.workspace.render_queue.pending.push_back(job);
        self.workspace.render_queue.status = "Render queued.".into();
    }

    fn report_render(&mut self, message: String) {
        self.workspace.log(message.clone());
        self.workspace.render_queue.status = message;
    }

    fn open_render_folder(&mut self, path: &Path) {
        if let Err(error) = std::fs::create_dir_all(path) {
            self.report_render(format!("Couldn't open output folder: {error}"));
        } else {
            self.open_render_path(path);
        }
    }

    fn open_render_path(&mut self, path: &Path) {
        #[cfg(target_os = "windows")]
        let command = "explorer.exe";
        #[cfg(target_os = "macos")]
        let command = "open";
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let command = "xdg-open";
        if let Err(error) = std::process::Command::new(command).arg(path).spawn() {
            self.report_render(format!("Couldn't open output: {error}"));
        }
    }

    pub(crate) fn render_queue_tick(&mut self, ctx: &Context) {
        #[cfg(feature = "capture")]
        if ctx.cumulative_pass_nr() == 0 {
            if let Some(output) = std::env::var_os("R3F_CAPTURE_RENDER_OUTPUT") {
                let q = &mut self.workspace.render_queue;
                q.output = Some(PathBuf::from(output));
                q.dimensions = [384, 216];
                q.full_range = false;
                q.range = [0, 2];
                q.encode_mp4 = std::env::var_os("R3F_CAPTURE_RENDER_MP4").is_some();
                self.queue_render(Source::ViewStill);
                self.queue_render(Source::ViewSequence);
            }
        }
        let q = &mut self.workspace.render_queue;
        if let Some(encoded) = q
            .encoder
            .as_ref()
            .and_then(|slot| slot.lock().unwrap().take())
        {
            q.encoder = None;
            match encoded {
                Ok(path) => {
                    let message = format!("Rendered MP4 to {} (PNG frames kept).", path.display());
                    q.last = Some(path);
                    self.report_render(message);
                }
                Err(error) => {
                    self.report_render(format!("PNG frames saved. MP4 encoding failed: {error}"))
                }
            }
        }
        let q = &mut self.workspace.render_queue;
        let outcome = q
            .complete
            .as_ref()
            .and_then(|slot| slot.lock().unwrap().take());
        if let Some(result) = outcome {
            q.complete = None;
            let job = q.running.as_mut().expect("completed frame has a job");
            match result {
                Ok(path) if job.next < job.end && !job.stop_after_frame => {
                    q.last = Some(path);
                    job.next += 1;
                }
                Ok(path) => {
                    q.last = Some(path);
                    let verb = if job.stop_after_frame {
                        "Canceled; kept"
                    } else {
                        "Rendered"
                    };
                    let completed = format!(
                        "{verb} {} PNG(s) in {}",
                        job.next - job.first + 1,
                        job.output.display()
                    );
                    if job.encode_mp4 && !job.stop_after_frame {
                        let slot: Complete = Arc::new(Mutex::new(None));
                        let done = slot.clone();
                        let dir = job.output.clone();
                        let (first, count) = (job.first, job.end - job.first + 1);
                        let repaint = ctx.clone();
                        q.encoder = Some(slot);
                        std::thread::spawn(move || {
                            let result = encode_preview(&dir, first, count);
                            *done.lock().unwrap() = Some(result);
                            repaint.request_repaint();
                        });
                        q.running = None;
                        self.report_render(
                            "PNG sequence complete; encoding MP4 with FFmpeg...".into(),
                        );
                    } else {
                        q.running = None;
                        self.report_render(completed);
                    }
                }
                Err(error) => {
                    q.running = None;
                    self.report_render(format!("Render stopped: {error}"));
                }
            }
        }
        let q = &mut self.workspace.render_queue;
        if q.running.is_none() && q.encoder.is_none() {
            q.running = q.pending.pop_front();
        }
        if q.complete.is_none() {
            if let Some(job) = &q.running {
                let output = job.frame_path();
                let size = job.size;
                let view = job.view();
                let slot: Complete = Arc::new(Mutex::new(None));
                q.complete = Some(slot.clone());
                let renderer = self.renderer.clone();
                let rect = ctx.screen_rect();
                let repaint = ctx.clone();
                ctx.layer_painter(LayerId::new(Order::Background, Id::new("render-queue-gl")))
                    .add(PaintCallback {
                        rect,
                        callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| {
                            let pixels = unsafe {
                                renderer.render_rgba(
                                    painter.gl(),
                                    &view,
                                    size,
                                    painter.intermediate_fbo(),
                                )
                            };
                            match pixels {
                                Ok(pixels) => {
                                    let slot = slot.clone();
                                    let output = output.clone();
                                    let repaint = repaint.clone();
                                    std::thread::spawn(move || {
                                        let result = image::save_buffer(
                                            &output,
                                            &pixels,
                                            size[0],
                                            size[1],
                                            image::ColorType::Rgba8,
                                        )
                                        .map(|_| output)
                                        .map_err(|e| e.to_string());
                                        *slot.lock().unwrap() = Some(result);
                                        repaint.request_repaint();
                                    });
                                }
                                Err(error) => {
                                    *slot.lock().unwrap() = Some(Err(error));
                                    repaint.request_repaint();
                                }
                            }
                        })),
                    });
            }
        }
        #[cfg(feature = "capture")]
        if std::env::var_os("R3F_CAPTURE_RENDER_OUTPUT").is_some()
            && self.workspace.render_queue.running.is_none()
            && self.workspace.render_queue.pending.is_empty()
            && self.workspace.render_queue.encoder.is_none()
        {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        let root = self.render_root();
        let q = &mut self.workspace.render_queue;
        if q.show {
            let mut open = true;
            let mut add = false;
            let mut choose = false;
            let mut folder = false;
            egui::Window::new("Movie Render Queue").open(&mut open).default_width(440.).show(ctx, |ui| {
                ui.label("Native PNG render · 24 fps timeline · no editor overlays");
                ComboBox::from_label("Render source").selected_text(q.source.label()).show_ui(ui, |ui| {
                    for source in Source::ALL { ui.selectable_value(&mut q.source, source, source.label()); }
                });
                ui.horizontal(|ui| {
                    ui.label("Size");
                    ui.add(DragValue::new(&mut q.dimensions[0]).range(16..=3840));
                    ui.label("×");
                    ui.add(DragValue::new(&mut q.dimensions[1]).range(16..=2160));
                    if ui.button("1080p").clicked() { q.dimensions = [1920, 1080]; }
                });
                if q.source.sequence() {
                    ui.checkbox(&mut q.encode_mp4, "Also encode MP4 (FFmpeg, video only)");
                    ui.checkbox(&mut q.full_range, "Use timeline playback range");
                    ui.add_enabled_ui(!q.full_range, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Start / end frame");
                            ui.add(DragValue::new(&mut q.range[0]).range(0..=MAX_FRAME));
                            ui.add(DragValue::new(&mut q.range[1]).range(0..=MAX_FRAME));
                        });
                    });
                }
                ui.checkbox(&mut q.use_viewport_look, "Apply viewport shading and post-process bypass");
                ui.small("Exports keyed transforms, rig and camera. No physics bake, audio or motion blur. MP4 preserves the PNG source.");
                ui.horizontal(|ui| {
                    if ui.button("Choose Output Folder…").clicked() { choose = true; }
                    if ui.button("Open Output Directory").clicked() { folder = true; }
                });
                ui.small(root.display().to_string());
                if ui.button("Add Job & Render").clicked() { add = true; }
                ui.separator();
                if let Some(job) = &q.running {
                    ui.label(job.progress());
                    if ui.button("Cancel After This Frame").clicked() {
                        // Keep the frame already submitted, and stop scheduling further frames.
                        let job = q.running.as_mut().unwrap();
                        job.stop_after_frame = true;
                    }
                } else if q.encoder.is_some() { ui.label("Encoding MP4..."); } else { ui.label("No active render"); }
                if !q.pending.is_empty() {
                    ui.label(format!("{} waiting", q.pending.len()));
                    if ui.button("Clear Waiting Jobs").clicked() { q.pending.clear(); }
                }
                ui.label(&q.status);
            });
            q.show = open;
            if choose {
                if let Some(dir) = rfd::FileDialog::new().set_directory(&root).pick_folder() {
                    self.workspace.render_queue.output = Some(dir);
                }
            }
            if add {
                self.queue_render(self.workspace.render_queue.source);
                ctx.request_repaint();
            }
            if folder {
                self.open_render_folder(&root);
            }
        }
    }
}

fn encode_preview(dir: &Path, first: u32, count: u32) -> Result<PathBuf, String> {
    let mut cmd = std::process::Command::new("ffmpeg");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd.current_dir(dir);
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-n",
        "-framerate",
        "24",
        "-start_number",
        &first.to_string(),
        "-i",
        "frame_%05d.png",
        "-frames:v",
        &count.to_string(),
        "-an",
        "-vf",
        "pad=ceil(iw/2)*2:ceil(ih/2)*2",
        "-c:v",
        "libx264",
        "-preset",
        "fast",
        "-crf",
        "19",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        "preview.mp4",
    ]);
    let output = cmd
        .output()
        .map_err(|err| format!("FFmpeg could not be started: {err}"))?;
    let path = dir.join("preview.mp4");
    if output.status.success() && std::fs::metadata(&path).is_ok_and(|info| info.len() > 0) {
        Ok(path)
    } else {
        let text = String::from_utf8_lossy(&output.stderr);
        Err(text.lines().take(3).collect::<Vec<_>>().join(" "))
    }
}

#[path = "motion_blur.rs"]
mod motion_blur;
#[path = "render_export.rs"]
mod render_export;

use crate::landscape::LandscapeMesh;
use crate::{camera::Camera, scene::Shape, stage::Lighting};
use eframe::glow::{self, HasContext};
use glam::{vec3, Mat4, Vec3};
use std::f32::consts::{PI, TAU};
use std::ops::Range;
use std::sync::{Arc, Mutex, Weak};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Shading {
    Lit,
    Unlit,
    Wireframe,
    Normals,
}

impl Shading {
    pub const ALL: [Self; 4] = [Self::Lit, Self::Unlit, Self::Wireframe, Self::Normals];
}

pub struct Item {
    pub model: Mat4,
    pub color: [u8; 3],
    pub shape: Shape,
    pub selected: bool,
    pub surface: Option<crate::material::Surface>,
    pub fracture_mesh: Option<Arc<crate::fracture_mesh::Mesh>>,
}

pub struct View {
    pub camera: Camera,
    pub items: Vec<Item>,
    pub grid: bool,
    pub terrain_components: bool,
    pub shading: Shading,
    pub lighting: Lighting,
    pub weather_time: f32,
    pub cloud_advection: [f32; 2],
    pub show_post: bool,
    pub landscape: Option<Arc<LandscapeMesh>>,
}

const SHADOW_SIZE: i32 = 2048;
pub struct Renderer {
    program: glow::Program,
    sky: glow::Program,
    shadow: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    fracture_vao: glow::VertexArray,
    fracture_vbo: glow::Buffer,
    landscape_vao: glow::VertexArray,
    landscape_vbo: glow::Buffer,
    uploaded_landscape: Mutex<Weak<LandscapeMesh>>,
    motion: Mutex<motion_blur::MotionBlur>,
    blur_program: Option<glow::Program>,
    map: glow::Texture,
    shadow_depth_sampler: glow::Sampler,
    fbo: glow::Framebuffer,
    cube: Range<i32>,
    sphere: Range<i32>,
    octants: [Range<i32>; 2],
}

fn meshes() -> (Vec<f32>, Range<i32>, Range<i32>, [Range<i32>; 2]) {
    let mut data = Vec::new();
    let corners = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)];
    // A rounded edge is shared by adjacent faces of a subdivided cube.
    let cuts = [-0.5, -0.49, -0.48, -0.47, 0.47, 0.48, 0.49, 0.5];
    for axis in 0..3 {
        for sign in [-1., 1.] {
            for i in 0..7 {
                for j in 0..7 {
                    for (u, v) in corners {
                        let mut point = Vec3::ZERO;
                        point[axis] = sign * 0.5;
                        point[(axis + 1) % 3] = cuts[i + u];
                        point[(axis + 2) % 3] = cuts[j + v];
                        let core = point.clamp(Vec3::splat(-0.47), Vec3::splat(0.47));
                        let normal = (point - core).normalize();
                        data.extend((core + normal * 0.03).to_array());
                        data.extend(normal.to_array());
                    }
                }
            }
        }
    }
    let cube = 0..(data.len() / 6) as i32;
    for lat in 0..32 {
        for lon in 0..64 {
            for (u, v) in corners {
                let a = PI * (lat + u) as f32 / 32.;
                let b = TAU * (lon + v) as f32 / 64.;
                let normal = vec3(a.sin() * b.cos(), a.cos(), a.sin() * b.sin());
                data.extend((normal * 0.5).to_array());
                data.extend(normal.to_array());
            }
        }
    }
    let sphere = cube.end..(data.len() / 6) as i32;
    let octants = [Shape::SphereOctant, Shape::SphereOctantMirrored].map(|shape| {
        let start = (data.len() / 6) as i32;
        for tri in crate::mesh_ops::sphere_octant_mesh(shape.sphere_octant_sign().unwrap()) {
            for (point, normal) in tri {
                data.extend(point.to_array());
                data.extend(normal.to_array());
            }
        }
        start..(data.len() / 6) as i32
    });
    (data, cube, sphere, octants)
}

// All GL calls run on eframe's rendering thread with its context current.
unsafe fn compile(gl: &glow::Context, vert: &str, frag: &str) -> Result<glow::Program, String> {
    let program = gl.create_program()?;
    for (kind, source) in [(glow::VERTEX_SHADER, vert), (glow::FRAGMENT_SHADER, frag)] {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            return Err(gl.get_shader_info_log(shader));
        }
        gl.attach_shader(program, shader);
        gl.delete_shader(shader);
    }
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        return Err(gl.get_program_info_log(program));
    }
    Ok(program)
}

impl Renderer {
    pub(crate) fn mesh_vertex_count(&self, shape: Shape) -> usize {
        match shape {
            Shape::Box => self.cube.len(),
            Shape::Sphere => self.sphere.len(),
            Shape::SphereOctant => self.octants[0].len(),
            Shape::SphereOctantMirrored => self.octants[1].len(),
        }
    }

    pub unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let vert = include_str!("object.vert");
        let display = include_str!("display.glsl");
        let clouds = include_str!("clouds.glsl");
        let weather_glsl = concat!(include_str!("weather_tornado.glsl"), "\n", include_str!("weather_particles.glsl"));
        let program = compile(
            gl,
            vert,
            &include_str!("object.frag").replace("// DISPLAY_COLOR", display).replace("// CLOUDS", clouds).replace("// WEATHER", weather_glsl),
        )?;
        let shadow = compile(gl, vert, "#version 330 core\nvoid main() {}")?;
        let sky = compile(
            gl,
            include_str!("sky.vert"),
            &include_str!("sky.frag").replace("// DISPLAY_COLOR", display).replace("// CLOUDS", clouds).replace("// WEATHER", weather_glsl),
        )?;
        let (data, cube, sphere, octants) = meshes();
        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(
            glow::ARRAY_BUFFER,
            bytemuck::cast_slice(&data),
            glow::STATIC_DRAW,
        );
        for i in 0..2 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_f32(i, 3, glow::FLOAT, false, 24, i as i32 * 12);
        }
        let fracture_vao = gl.create_vertex_array()?;
        let fracture_vbo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(fracture_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(fracture_vbo));
        for i in 0..2 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_f32(i, 3, glow::FLOAT, false, 24, i as i32 * 12);
        }
        let landscape_vao = gl.create_vertex_array()?;
        let landscape_vbo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(landscape_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(landscape_vbo));
        for i in 0..2 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_f32(i, 3, glow::FLOAT, false, 24, i as i32 * 12);
        }
        gl.bind_vertex_array(None);
        let map = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(map));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::DEPTH_COMPONENT24 as i32,
            SHADOW_SIZE,
            SHADOW_SIZE,
            0,
            glow::DEPTH_COMPONENT,
            glow::UNSIGNED_INT,
            glow::PixelUnpackData::Slice(None),
        );
        for (param, val) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE),
            (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, param, val as i32);
        }
        let shadow_depth_sampler = gl.create_sampler()?;
        for (param, val) in [
            (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
            (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_COMPARE_MODE, glow::NONE),
        ] {
            gl.sampler_parameter_i32(shadow_depth_sampler, param, val as i32);
        }
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::DEPTH_ATTACHMENT,
            glow::TEXTURE_2D,
            Some(map),
            0,
        );
        gl.draw_buffer(glow::NONE);
        gl.read_buffer(glow::NONE);
        if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            return Err("Shadow buffer creation failed".into());
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(Self {
            program,
            shadow,
            sky,
            vao,
            vbo,
            fracture_vao,
            fracture_vbo,
            landscape_vao,
            landscape_vbo,
            uploaded_landscape: Mutex::new(Weak::new()),
            motion: Mutex::default(),
            blur_program: compile(
                gl,
                include_str!("sky.vert"),
                &include_str!("motion_blur.glsl")
                    .replace("// DISPLAY_COLOR", display)
                    .replace("// POST_DEPTH", include_str!("post_depth.glsl")),
            )
            .map_err(|e| eprintln!("Native post-processing compositor disabled: {e}"))
            .ok(),
            map,
            shadow_depth_sampler,
            fbo,
            cube,
            sphere,
            octants,
        })
    }

    unsafe fn objects(&self, gl: &glow::Context, view: &View, program: glow::Program, vp: Mat4) {
        let loc = |name: &str| gl.get_uniform_location(program, name);
        gl.use_program(Some(program));
        gl.uniform_matrix_4_f32_slice(loc("vp").as_ref(), false, &vp.to_cols_array());
        let model = loc("model");
        let color = loc("color");
        let flags = loc("flags");
        let material = loc("material_enabled");
        let material_color = loc("material_color");
        let material_values = loc("material_values");
        let material_emission = loc("material_emission");
        let mut fracture_vertices = Vec::new();
        let fracture_ranges: Vec<_> = view.items.iter().map(|item| {
            item.fracture_mesh.as_ref().map(|mesh| [false, true].map(|interior| {
                let start = (fracture_vertices.len() / 6) as i32;
                for face in mesh.faces.iter().filter(|f| f.interior == interior) {
                    let normal = face.normal().to_array();
                    for edge in face.vertices[1..].windows(2) {
                        for p in [face.vertices[0], edge[0], edge[1]] {
                            fracture_vertices.extend_from_slice(&p);
                            fracture_vertices.extend_from_slice(&normal);
                        }
                    }
                }
                start..(fracture_vertices.len() / 6) as i32
            }))
        }).collect();
        if !fracture_vertices.is_empty() {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.fracture_vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&fracture_vertices), glow::STREAM_DRAW);
        }
        gl.bind_vertex_array(Some(self.vao));
        for (o, fracture) in view.items.iter().zip(fracture_ranges) {
            gl.uniform_matrix_4_f32_slice(model.as_ref(), false, &o.model.to_cols_array());
            if program == self.program {
                let [r, g, b] = o.color.map(|v| v as f32 / 255.);
                gl.uniform_3_f32(color.as_ref(), r, g, b);
                gl.uniform_1_i32(material.as_ref(), i32::from(o.surface.is_some()));
                if let Some(s) = o.surface {
                    gl.uniform_3_f32_slice(material_color.as_ref(), &s.color);
                    gl.uniform_2_f32(material_values.as_ref(), s.metallic, s.roughness);
                    gl.uniform_3_f32_slice(material_emission.as_ref(), &s.emission);
                }
                let platform = fracture.is_none() && o.shape == Shape::Box
                    && o.model.x_axis.length() > 6.
                    && o.model.z_axis.length() > 6.
                    && o.model.y_axis.length() < 1.;
                gl.uniform_3_i32(
                    flags.as_ref(),
                    o.selected as i32,
                    platform as i32,
                    view.grid as i32,
                );
            }
            if let Some([outside, inside]) = fracture {
                gl.bind_vertex_array(Some(self.fracture_vao));
                if !outside.is_empty() {
                    gl.draw_arrays(glow::TRIANGLES, outside.start, outside.len() as i32);
                }
                if !inside.is_empty() {
                    if program == self.program {
                        let [r,g,b] = [0.74,0.58,0.40].map(|v| v as f32);
                        let [a,c,d] = o.color.map(|v| v as f32);
                        let cut_rgb = [a*r,c*g,d*b].map(|v| v.round() / 255.);
                        gl.uniform_3_f32_slice(color.as_ref(), &cut_rgb);
                        gl.uniform_1_i32(material.as_ref(), 0);
                    }
                    gl.draw_arrays(glow::TRIANGLES, inside.start, inside.len() as i32);
                }
                gl.bind_vertex_array(Some(self.vao));
                continue;
            }
            let range = match o.shape {
                Shape::Box => &self.cube,
                Shape::Sphere => &self.sphere,
                Shape::SphereOctant => &self.octants[0],
                Shape::SphereOctantMirrored => &self.octants[1],
            };
            gl.draw_arrays(glow::TRIANGLES, range.start, range.end - range.start);
        }
    }

    unsafe fn draw_landscape(&self, gl: &glow::Context, view: &View, program: glow::Program) {
        let Some(mesh) = &view.landscape else {
            return;
        };
        gl.bind_vertex_array(Some(self.landscape_vao));
        let mut last = self.uploaded_landscape.lock().unwrap();
        let current = Arc::downgrade(mesh);
        if !Weak::ptr_eq(&last, &current) {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.landscape_vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&mesh.vertices),
                glow::STATIC_DRAW,
            );
            *last = current;
        }
        drop(last);
        let loc = |name| gl.get_uniform_location(program, name);
        gl.uniform_matrix_4_f32_slice(
            loc("model").as_ref(),
            false,
            &Mat4::IDENTITY.to_cols_array(),
        );
        if program == self.program {
            gl.uniform_3_i32(loc("flags").as_ref(), 0, 0, 0);
            gl.uniform_1_i32(loc("material_enabled").as_ref(), 0);
        }
        let color = loc("color");
        let eye = view.camera.eye();
        let batches = std::iter::once(&mesh.sections).chain(
            mesh.chunks
                .iter()
                .map(|chunk| chunk.sections(eye, mesh.lod_distance)),
        );
        for (section, (range, rgb)) in batches.flat_map(|sections| sections.iter().enumerate()) {
            if range.is_empty() {
                continue;
            }
            if program == self.program {
                gl.uniform_3_i32(
                    loc("flags").as_ref(),
                    0,
                    match (section, mesh.pale_ground) {
                        (0, true) => 2,
                        (0, false) => 3,
                        _ => 0,
                    },
                    0,
                );
                let [r, g, b] = rgb.map(|v| v as f32 / 255.);
                gl.uniform_3_f32(color.as_ref(), r, g, b);
            }
            gl.draw_arrays(glow::TRIANGLES, range.start, range.end - range.start);
        }
    }

    pub unsafe fn paint(
        &self,
        gl: &glow::Context,
        view: &View,
        rect: [i32; 4],
        target: Option<glow::Framebuffer>,
    ) {
        let mut motion = self.motion.lock().unwrap_or_else(|e| e.into_inner());
        self.paint_impl(gl, view, rect, target, Some(&mut motion));
    }

    /// Inspector previews share the scene shaders but never mutate viewport motion history.
    pub unsafe fn paint_inspector(&self, gl: &glow::Context, view: &View, rect: [i32; 4], target: Option<glow::Framebuffer>) {
        self.paint_impl(gl, view, rect, target, None);
    }

    unsafe fn paint_impl(&self, gl: &glow::Context, view: &View, rect: [i32; 4], target: Option<glow::Framebuffer>, mut motion: Option<&mut motion_blur::MotionBlur>) {
        let [x, y, w, h] = rect;
        if w <= 0 || h <= 0 {
            return;
        }
        let vp = view.camera.vp(w as f32 / h as f32);
        let focus = view.camera.focus;
        let lit = view.shading == Shading::Lit;
        let light = view.lighting.sun();
        let casting = lit && light.y > 0.;
        let weather = view.lighting.weather;
        let flash = if lit { weather.flash(view.weather_time) } else { 0. };
        let up = if light.y.abs() > 0.98 {
            Vec3::Z
        } else {
            Vec3::Y
        };
        let gain = if lit {
            2.0_f32.powf(view.lighting.exposure_ev)
        } else {
            1.
        };
        let sky_brightness = if lit {
            view.lighting.sky_brightness
        } else {
            1.
        };
        let tone_mapping = if lit {
            view.lighting.tone_mapping as i32
        } else {
            0
        };
        let intensity =
            if lit && view.show_post && view.lighting.post.enabled && self.blur_program.is_some() {
                view.lighting.post.motion_blur
            } else {
                0.
            };
        let post = view.lighting.post;
        let perspective = view.camera.projection == crate::camera::Projection::Perspective;
        let advanced = lit
            && view.show_post
            && self.blur_program.is_some()
            && post.needs_framebuffer(perspective);
        let blur = motion.as_mut().and_then(|motion| motion.prepare(gl, view.camera, vp, rect, intensity, advanced));
        let [draw_x, draw_y] = if blur.is_some() { [0, 0] } else { [x, y] };
        let sun_tint = view.lighting.sun_tint();
        let pale = view.landscape.as_ref().is_some_and(|mesh| mesh.pale_ground);
        let display_uniforms = |program, raw: bool, origin_x: i32, origin_y: i32| {
            let [wind_x, wind_z] = weather.wind();
            let effects = lit && perspective;
            let (sin, cos) = view.camera.yaw.sin_cos();
            let wloc = |name| gl.get_uniform_location(program, name);
            gl.uniform_4_f32(wloc("weather_params").as_ref(), view.weather_time,
                weather.rate, weather.particle_scale, flash);
            gl.uniform_4_f32(wloc("weather_motion").as_ref(), wind_x, wind_z, weather.gust,
                if lit { weather.wetness } else { 0. });
            gl.uniform_3_f32(wloc("weather_funnel").as_ref(), weather.tornado_x, weather.tornado_z,
                if effects { weather.tornado } else { 0. });
            gl.uniform_1_i32(wloc("weather_kind").as_ref(), if effects { weather.precipitation as i32 } else { 0 });
            gl.uniform_2_f32(wloc("weather_right").as_ref(), cos, -sin);
            let loc = |name| gl.get_uniform_location(program, name);
            gl.uniform_1_f32(loc("exposure").as_ref(), gain);
            gl.uniform_1_f32(loc("sky_brightness").as_ref(), sky_brightness);
            gl.uniform_1_i32(loc("tone_mapping").as_ref(), tone_mapping);
            gl.uniform_1_i32(loc("linear_output").as_ref(), raw as i32);
            gl.uniform_1_f32(
                loc("sun_strength").as_ref(),
                if lit { view.lighting.sun_strength + flash * 2.5 } else { 1. },
            );
            gl.uniform_1_f32(
                loc("fog_density").as_ref(),
                if lit { view.lighting.fog_density } else { 0. },
            );
            gl.uniform_1_f32(
                loc("cloud_cover").as_ref(),
                if lit && perspective { view.lighting.cloud_cover } else { 0. },
            );
            gl.uniform_1_f32(loc("cloud_base_m").as_ref(), view.lighting.cloud_base_m);
            gl.uniform_2_f32(loc("cloud_advection_m").as_ref(), view.cloud_advection[0], view.cloud_advection[1]);
            gl.uniform_3_f32_slice(loc("sun_tint").as_ref(), &sun_tint.to_array());
            gl.uniform_1_f32(
                loc("sun_radius").as_ref(),
                if lit && view.lighting.sun_disk {
                    (view.lighting.sun_source_angle_deg * 0.5).to_radians()
                } else {
                    0.
                },
            );
            if let Some(mesh) = &view.landscape {
                gl.uniform_4_f32_slice(loc("terrain_grid").as_ref(), &mesh.terrain_grid);
                gl.uniform_2_f32(loc("terrain_tile_scale").as_ref(), mesh.surface.checker_size_m, mesh.surface.grid_step_m);
                gl.uniform_3_f32_slice(loc("terrain_light").as_ref(), &mesh.surface.light_srgb.map(|v| f32::from(v) / 255.));
                gl.uniform_3_f32_slice(loc("terrain_dark").as_ref(), &mesh.surface.dark_srgb.map(|v| f32::from(v) / 255.));
            }
            gl.uniform_1_i32(loc("terrain_grid_on").as_ref(), (view.grid && pale) as i32);
            gl.uniform_1_i32(loc("terrain_components_on").as_ref(), view.terrain_components as i32);
            gl.uniform_3_f32_slice(loc("sun").as_ref(), &light.to_array());
            let post = view.lighting.post;
            gl.uniform_1_i32(
                loc("apply_post").as_ref(),
                (lit && view.show_post && post.active()) as i32,
            );
            gl.uniform_4_f32(
                loc("post_frame").as_ref(),
                origin_x as f32,
                origin_y as f32,
                w as f32,
                h as f32,
            );
            gl.uniform_3_f32(
                loc("post_vignette").as_ref(),
                post.vignette_intensity,
                post.vignette_radius,
                post.vignette_softness,
            );
            gl.uniform_2_f32(loc("post_grade").as_ref(), post.saturation, post.contrast);
            gl.uniform_2_f32(loc("post_balance").as_ref(), post.brightness, post.hue_shift_deg / 360.);
            gl.uniform_3_f32(loc("post_tint").as_ref(), post.grayscale, post.sepia, post.gamma);
            gl.uniform_1_i32(loc("post_color_depth").as_ref(), i32::from(post.color_depth));
        };
        let extent = (view.camera.radius * 0.75).clamp(12., 150.);
        let light_vp = Mat4::orthographic_rh_gl(-extent, extent, -extent, extent, 0.1, extent * 6.)
            * Mat4::look_at_rh(focus + light * extent * 3., focus, up);
        gl.disable(glow::BLEND);
        gl.disable(glow::SCISSOR_TEST);
        gl.bind_vertex_array(Some(self.vao));
        gl.enable(glow::DEPTH_TEST);
        gl.depth_mask(true);
        gl.depth_func(glow::LESS);
        if casting {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.viewport(0, 0, SHADOW_SIZE, SHADOW_SIZE);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(1.6, 3.);
            self.objects(gl, view, self.shadow, light_vp);
            self.draw_landscape(gl, view, self.shadow);
            gl.disable(glow::POLYGON_OFFSET_FILL);
        }
        gl.bind_framebuffer(
            glow::FRAMEBUFFER,
            blur.as_ref().map(|plan| plan.target).or(target),
        );
        gl.viewport(draw_x, draw_y, w, h);
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(draw_x, draw_y, w, h);
        gl.clear(glow::DEPTH_BUFFER_BIT);
        gl.disable(glow::DEPTH_TEST);
        gl.use_program(Some(self.sky));
        display_uniforms(self.sky, blur.is_some(), draw_x, draw_y);
        let eye = view.camera.eye().to_array();
        gl.uniform_3_f32_slice(gl.get_uniform_location(self.sky, "eye").as_ref(), &eye);
        gl.uniform_3_f32_slice(gl.get_uniform_location(self.sky, "sun").as_ref(), &light.to_array());
        gl.uniform_matrix_4_f32_slice(
            gl.get_uniform_location(self.sky, "inv_vp").as_ref(),
            false,
            &vp.inverse().to_cols_array(),
        );
        gl.uniform_1_i32(
            gl.get_uniform_location(self.sky, "projection").as_ref(),
            view.camera.projection as i32,
        );
        gl.uniform_1_i32(
            gl.get_uniform_location(self.sky, "grid").as_ref(),
            (view.grid && !pale) as i32,
        );
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        gl.enable(glow::DEPTH_TEST);
        gl.use_program(Some(self.program));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.map));
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.map));
        gl.bind_sampler(1, Some(self.shadow_depth_sampler));
        gl.active_texture(glow::TEXTURE0);
        let loc = |name: &str| gl.get_uniform_location(self.program, name);
        gl.uniform_1_i32(loc("shadow_depth").as_ref(), 1);
        // Convert orthographic depth separation to world-space penumbra, in map texels.
        let angular_radius = (0.5 * view.lighting.sun_source_angle_deg).to_radians().tan();
        gl.uniform_1_f32(
            loc("shadow_penumbra").as_ref(),
            (6. * extent - 0.1) * angular_radius * SHADOW_SIZE as f32 / (2. * extent),
        );
        gl.uniform_1_i32(loc("shading").as_ref(), view.shading as i32);
        gl.uniform_1_i32(loc("shadow_map").as_ref(), 0);
        gl.uniform_1_i32(loc("casts_sun").as_ref(), casting as i32);
        display_uniforms(self.program, blur.is_some(), draw_x, draw_y);
        gl.uniform_3_f32_slice(loc("eye").as_ref(), &eye);
        gl.uniform_3_f32_slice(loc("sun").as_ref(), &light.to_array());
        gl.uniform_matrix_4_f32_slice(loc("light_vp").as_ref(), false, &light_vp.to_cols_array());
        if view.shading == Shading::Wireframe {
            gl.polygon_mode(glow::FRONT_AND_BACK, glow::LINE);
        }
        self.objects(gl, view, self.program, vp);
        self.draw_landscape(gl, view, self.program);
        if view.shading == Shading::Wireframe {
            gl.polygon_mode(glow::FRONT_AND_BACK, glow::FILL);
        }
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.active_texture(glow::TEXTURE1);
        gl.bind_sampler(1, None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.active_texture(glow::TEXTURE0);
        gl.disable(glow::DEPTH_TEST);
        if let (Some(plan), Some(program)) = (blur, self.blur_program) {
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
            gl.viewport(x, y, w, h);
            gl.scissor(x, y, w, h);
            gl.use_program(Some(program));
            display_uniforms(program, false, x, y);
            let uniform = |name| gl.get_uniform_location(program, name);
            gl.uniform_2_f32(
                uniform("bloom").as_ref(),
                post.bloom_intensity,
                post.bloom_threshold,
            );
            gl.uniform_3_f32(
                uniform("dof").as_ref(),
                if perspective { post.dof_strength } else { 0. },
                post.focus_distance,
                post.focus_range,
            );
            gl.uniform_1_f32(
                uniform("ambient_occlusion").as_ref(),
                if perspective {
                    post.ambient_occlusion
                } else {
                    0.
                },
            );
            gl.uniform_4_f32(
                uniform("lens").as_ref(),
                post.film_grain,
                post.chromatic_aberration,
                post.sharpen,
                post.lens_distortion,
            );
            gl.uniform_1_i32(uniform("use_fxaa").as_ref(), post.fxaa as i32);
            gl.uniform_4_f32(
                uniform("post_screen_effects").as_ref(),
                post.pixelation, post.scanlines, post.dot_screen, post.tilt_shift,
            );
            gl.uniform_2_f32(
                uniform("post_debug").as_ref(),
                if perspective { post.depth_debug } else { 0. },
                if perspective { post.depth_outline } else { 0. },
            );
            if let Some(motion) = motion.as_mut() { motion.resolve(gl, program, plan); }
        }
        gl.bind_vertex_array(None);
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        self.motion
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .destroy_target(gl);
        if let Some(p) = self.blur_program {
            gl.delete_program(p);
        }
        for p in [self.program, self.sky, self.shadow] {
            gl.delete_program(p);
        }
        gl.delete_vertex_array(self.vao);
        gl.delete_buffer(self.vbo);
        gl.delete_vertex_array(self.fracture_vao);
        gl.delete_buffer(self.fracture_vbo);
        gl.delete_vertex_array(self.landscape_vao);
        gl.delete_buffer(self.landscape_vbo);
        gl.delete_sampler(self.shadow_depth_sampler);
        gl.delete_texture(self.map);
        gl.delete_framebuffer(self.fbo);
    }
}

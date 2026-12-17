//! Camera-only motion blur, using the current raster depth and last viewport camera.
use crate::camera::{Camera, Projection};
use eframe::glow::{self, HasContext};
use glam::Mat4;
use std::time::Instant;

struct History {
    camera: Camera,
    vp: Mat4,
    rect: [i32; 4],
    at: Instant,
}

#[derive(Default)]
pub(crate) struct MotionBlur {
    history: Option<History>,
    target: Option<Target>,
}

struct Target {
    size: [i32; 2],
    fbo: glow::Framebuffer,
    color: glow::Texture,
    depth: glow::Texture,
}

pub(crate) struct Resolve {
    pub(crate) target: glow::Framebuffer,
    transform: Mat4,
    shutter: f32,
}

fn reprojection(previous: Mat4, current: Mat4) -> Mat4 {
    previous * current.inverse()
}

impl MotionBlur {
    pub(crate) unsafe fn prepare(
        &mut self,
        gl: &glow::Context,
        camera: Camera,
        vp: Mat4,
        rect: [i32; 4],
        intensity: f32,
        has_effects: bool,
    ) -> Option<Resolve> {
        let mut transform = Mat4::IDENTITY;
        let mut shutter = 0.;
        if intensity > 0. && camera.projection == Projection::Perspective {
            let now = Instant::now();
            let old = self.history.replace(History {
                camera,
                vp,
                rect,
                at: now,
            });
            if let Some(old) = old {
                let dt = now.duration_since(old.at).as_secs_f32();
                let movement = camera.eye().distance(old.camera.eye());
                let turn = (camera.yaw - old.camera.yaw)
                    .abs()
                    .max((camera.pitch - old.camera.pitch).abs());
                if old.rect == rect
                    && camera.fov_deg == old.camera.fov_deg
                    && dt <= 0.15
                    && movement <= 0.8
                    && turn <= 0.22
                    && !vp.abs_diff_eq(old.vp, 0.00001)
                {
                    let t = reprojection(old.vp, vp);
                    if t.is_finite() {
                        transform = t;
                        shutter = intensity * ((1. / 48.) / dt.max(1. / 240.)).clamp(0., 2.);
                    }
                }
            }
        } else {
            self.history = None;
        }
        if !has_effects && shutter == 0. {
            return None;
        }
        let size = [rect[2], rect[3]];
        if !self
            .target
            .as_ref()
            .is_some_and(|target| target.size == size)
        {
            self.destroy_target(gl);
            self.target = Target::new(gl, size).map_err(|err| eprintln!("{err}")).ok();
        }
        Some(Resolve {
            target: self.target.as_ref()?.fbo,
            transform,
            shutter,
        })
    }

    pub(crate) unsafe fn resolve(&self, gl: &glow::Context, program: glow::Program, plan: Resolve) {
        let Some(target) = self.target.as_ref() else {
            return;
        };
        let loc = |n| gl.get_uniform_location(program, n);
        gl.uniform_1_i32(loc("image").as_ref(), 0);
        gl.uniform_1_i32(loc("depth_image").as_ref(), 1);
        gl.uniform_2_f32(
            loc("size").as_ref(),
            target.size[0] as f32,
            target.size[1] as f32,
        );
        gl.uniform_1_f32(loc("shutter").as_ref(), plan.shutter);
        gl.uniform_matrix_4_f32_slice(
            loc("current_to_previous").as_ref(),
            false,
            &plan.transform.to_cols_array(),
        );
        for (unit, texture) in [
            (glow::TEXTURE0, target.color),
            (glow::TEXTURE1, target.depth),
        ] {
            gl.active_texture(unit);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        }
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        for unit in [glow::TEXTURE1, glow::TEXTURE0] {
            gl.active_texture(unit);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    pub(crate) unsafe fn destroy_target(&mut self, gl: &glow::Context) {
        if let Some(t) = self.target.take() {
            gl.delete_framebuffer(t.fbo);
            gl.delete_texture(t.color);
            gl.delete_texture(t.depth);
        }
    }
}

impl Target {
    unsafe fn new(gl: &glow::Context, size: [i32; 2]) -> Result<Self, String> {
        let fbo = gl.create_framebuffer()?;
        let color = match gl.create_texture() {
            Ok(t) => t,
            Err(e) => {
                gl.delete_framebuffer(fbo);
                return Err(e);
            }
        };
        let depth = match gl.create_texture() {
            Ok(t) => t,
            Err(e) => {
                gl.delete_framebuffer(fbo);
                gl.delete_texture(color);
                return Err(e);
            }
        };
        gl.active_texture(glow::TEXTURE0);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        for (t, internal, format, kind, attachment) in [
            (
                color,
                glow::RGBA16F,
                glow::RGBA,
                glow::HALF_FLOAT,
                glow::COLOR_ATTACHMENT0,
            ),
            (
                depth,
                glow::DEPTH_COMPONENT24,
                glow::DEPTH_COMPONENT,
                glow::UNSIGNED_INT,
                glow::DEPTH_ATTACHMENT,
            ),
        ] {
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                internal as i32,
                size[0],
                size[1],
                0,
                format,
                kind,
                glow::PixelUnpackData::Slice(None),
            );
            let filtering = if attachment == glow::COLOR_ATTACHMENT0 {
                glow::LINEAR
            } else {
                glow::NEAREST
            };
            for (p, v) in [
                (glow::TEXTURE_MIN_FILTER, filtering),
                (glow::TEXTURE_MAG_FILTER, filtering),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, p, v as i32);
            }
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, attachment, glow::TEXTURE_2D, Some(t), 0);
        }
        gl.bind_texture(glow::TEXTURE_2D, None);
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        if status != glow::FRAMEBUFFER_COMPLETE {
            gl.delete_framebuffer(fbo);
            gl.delete_texture(color);
            gl.delete_texture(depth);
            return Err(format!("Camera blur framebuffer incomplete ({status:#x})"));
        }
        Ok(Self {
            size,
            fbo,
            color,
            depth,
        })
    }
}

#[test]
fn motion_reprojection_maps_current_clip_to_previous_clip() {
    use glam::{vec3, vec4};
    let proj = Mat4::perspective_rh_gl(1., 1.7, 0.03, 3000.);
    let previous = proj * Mat4::look_at_rh(vec3(0., 1., 3.), vec3(0., 1., 0.), glam::Vec3::Y);
    let current = proj * Mat4::look_at_rh(vec3(0.2, 1., 3.), vec3(0.2, 1., 0.), glam::Vec3::Y);
    let p = vec4(0., 1., 0., 1.);
    let projected = reprojection(previous, current) * current * p;
    assert!(projected.abs_diff_eq(previous * p, 0.0001));
    let near_shift = ((current * p).x / (current * p).w).abs();
    let far_p = vec4(0., 1., -12., 1.);
    let far_shift = ((current * far_p).x / (current * far_p).w).abs();
    assert!(near_shift > far_shift * 4.);
    assert!(reprojection(current, current).abs_diff_eq(Mat4::IDENTITY, 0.0001));
}

use glam::{vec3, Mat4, Vec2, Vec3};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(i32)]
pub enum Projection {
    #[default]
    Perspective,
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}
impl Projection {
    pub const ALL: [Self; 7] = [
        Self::Perspective,
        Self::Top,
        Self::Bottom,
        Self::Front,
        Self::Back,
        Self::Left,
        Self::Right,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Perspective => "Perspective",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Front => "Front",
            Self::Back => "Back",
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }

    fn axes(self) -> Option<(Vec3, Vec3)> {
        Some(match self {
            Self::Perspective => return None,
            Self::Top => (Vec3::Y, Vec3::NEG_Z),
            Self::Bottom => (Vec3::NEG_Y, Vec3::Z),
            Self::Front => (Vec3::Z, Vec3::Y),
            Self::Back => (Vec3::NEG_Z, Vec3::Y),
            Self::Left => (Vec3::NEG_X, Vec3::Y),
            Self::Right => (Vec3::X, Vec3::Y),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bookmark {
    pub slot: u8,
    pub camera: SavedCamera,
    pub projection: Projection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fov_deg: Option<f32>,
}

impl Bookmark {
    pub fn new(slot: u8, camera: Camera) -> Self {
        Self {
            slot,
            camera: camera.saved(),
            projection: camera.projection,
            fov_deg: camera.fov_deg,
        }
    }

    pub fn valid(self) -> bool {
        (1..=9).contains(&self.slot)
            && self.camera.valid()
            && self.fov_deg.is_none_or(|fov| (15. ..=110.).contains(&fov))
    }

    pub fn restore(self) -> Camera {
        Camera {
            projection: self.projection,
            fov_deg: self.fov_deg,
            ..self.camera.into()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub radius: f32,
    pub projection: Projection,
    pub fov_deg: Option<f32>,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            focus: vec3(0., 1.12, 0.),
            yaw: 0.55,
            pitch: 0.46,
            radius: 20.5,
            projection: Projection::Perspective,
            fov_deg: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedCamera {
    pub focus: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub radius: f32,
}

impl SavedCamera {
    pub fn valid(self) -> bool {
        self.focus.iter().all(|n| (-10_000. ..=10_000.).contains(n))
            && (-std::f32::consts::PI..=std::f32::consts::PI).contains(&self.yaw)
            && (-1.571..=1.571).contains(&self.pitch)
            && (0.4..=750.).contains(&self.radius)
    }
}

impl From<SavedCamera> for Camera {
    fn from(c: SavedCamera) -> Self {
        Self {
            focus: c.focus.into(),
            yaw: c.yaw,
            pitch: c.pitch,
            radius: c.radius,
            projection: Projection::Perspective,
            fov_deg: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlyMotion {
    velocity: Vec3,
}

impl FlyMotion {
    /// Camera-relative flight with world-up rise. Integrate the velocity filter
    /// analytically so distance is consistent across normal viewport frame rates.
    pub fn step(&mut self, camera: &mut Camera, axis: Vec3, speed: f32, dt: f32) {
        if camera.projection != Projection::Perspective || !dt.is_finite() {
            return;
        }
        let dt = dt.clamp(0., 0.05);
        let forward = (camera.focus - camera.eye()).normalize_or_zero();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let direction = (right * axis.x + Vec3::Y * axis.y + forward * axis.z).clamp_length_max(1.);
        let desired = direction * speed;
        const RESPONSE: f32 = 14.;
        let previous_offset = self.velocity - desired;
        let blend = -(-RESPONSE * dt).exp_m1();
        camera.focus += desired * dt + previous_offset * (blend / RESPONSE);
        self.velocity -= previous_offset * blend;
    }
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        if let Some((axis, _)) = self.projection.axes() {
            // Keep the near plane well away from the zoomed area.
            return self.focus + axis * 1_500.;
        }
        self.focus
            + self.radius
                * vec3(
                    self.yaw.sin() * self.pitch.cos(),
                    self.pitch.sin(),
                    self.yaw.cos() * self.pitch.cos(),
                )
    }

    pub fn saved(self) -> SavedCamera {
        let yaw = (self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        SavedCamera {
            focus: self
                .focus
                .clamp(Vec3::splat(-10_000.), Vec3::splat(10_000.))
                .to_array(),
            yaw,
            pitch: self.pitch,
            radius: self.radius,
        }
    }

    pub fn orbit_with_sensitivity(&mut self, delta: Vec2, sensitivity: f32) {
        self.orbit(delta * sensitivity);
    }

    pub fn pilot_look(&mut self, delta: Vec2) {
        let eye = self.eye();
        self.orbit(delta);
        self.focus += eye - self.eye();
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(
            self.eye(),
            self.focus,
            self.projection.axes().map_or(Vec3::Y, |(_, up)| up),
        )
    }

    pub fn vp(&self, aspect: f32) -> Mat4 {
        if self.projection != Projection::Perspective {
            let half_height = self.radius * 0.505 / aspect.clamp(0.35, 1.30);
            return Mat4::orthographic_rh_gl(
                -half_height * aspect,
                half_height * aspect,
                -half_height,
                half_height,
                0.03,
                3000.,
            ) * self.view();
        }
        Mat4::perspective_rh_gl(self.vertical_fov(aspect), aspect, 0.03, 3000.) * self.view()
    }

    pub fn vertical_fov(&self, aspect: f32) -> f32 {
        self.fov_deg.map_or_else(
            || 2. * (0.505 / aspect.clamp(0.35, 1.30)).atan(),
            f32::to_radians,
        )
    }

    pub fn ray(&self, point: Vec2, aspect: f32) -> (Vec3, Vec3) {
        let inverse = self.vp(aspect).inverse();
        if let Some((axis, _)) = self.projection.axes() {
            return (inverse.project_point3(point.extend(-1.)), -axis);
        }
        let world = inverse.project_point3(point.extend(0.95));
        let eye = self.eye();
        (eye, (world - eye).normalize())
    }

    pub fn pan(&mut self, delta: Vec2) {
        let offset = self
            .view()
            .inverse()
            .transform_vector3(vec3(-delta.x, delta.y, 0.));
        self.focus += offset * self.radius;
    }

    pub fn orbit(&mut self, delta: Vec2) {
        self.yaw -= delta.x * 0.006;
        self.pitch = (self.pitch + delta.y * 0.006).clamp(-1.5, 1.5);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn orbit_sensitivity_scales_rotation_without_moving_the_pivot() {
        let initial = Camera::default();
        let (mut fine, mut fast) = (initial, initial);
        let drag = Vec2::new(20., 6.);
        fine.orbit_with_sensitivity(drag, 0.25);
        fast.orbit_with_sensitivity(drag, 2.);
        assert!(((fine.yaw - initial.yaw) * 8. - (fast.yaw - initial.yaw)).abs() < 1e-5);
        assert!(((fine.pitch - initial.pitch) * 8. - (fast.pitch - initial.pitch)).abs() < 1e-5);
        assert_eq!((fine.focus, fine.radius), (initial.focus, initial.radius));
        assert_eq!((fast.focus, fast.radius), (initial.focus, initial.radius));
    }

    use super::*;
    #[test]
    fn piloting_turns_without_orbiting_the_eye() {
        let mut c = Camera::default();
        let eye = c.eye();
        c.pilot_look(Vec2::new(80., 18.));
        assert!((eye - c.eye()).length() < 1e-5);
        let stored = c.saved();
        assert!(stored.valid());
        assert!((Camera::from(stored).eye() - eye).length() < 1e-5);
    }

    #[test]
    fn fly_ramps_without_mouse_motion_and_is_frame_rate_independent() {
        let initial = Camera::default();
        let run = |rate: u32| {
            let mut camera = initial;
            let mut fly = FlyMotion::default();
            let dt = 1. / rate as f32;
            fly.step(&mut camera, Vec3::Z, 7., dt);
            assert!(camera.eye().distance(initial.eye()) > 0.);
            assert!(camera.eye().distance(initial.eye()) < 7. * dt);
            for _ in 1..rate {
                fly.step(&mut camera, Vec3::Z, 7., dt);
            }
            let forward = (initial.focus - initial.eye()).normalize();
            assert!(camera.eye().distance(initial.eye()) > 6.);
            assert!((camera.eye() - initial.eye()).normalize().dot(forward) > 0.99999);
            assert_eq!(camera.radius, initial.radius);
            camera.eye()
        };
        assert!(run(30).distance(run(120)) < 1e-4);
    }

    #[test]
    fn fly_uses_world_up_caps_hitches_and_resets_on_new_press() {
        let initial = Camera::default();
        let mut camera = initial;
        let mut fly = FlyMotion::default();
        fly.step(&mut camera, Vec3::Y, 7., 30.);
        let offset = camera.eye() - initial.eye();
        assert!(offset.abs_diff_eq(Vec3::Y * offset.y, 1e-5));
        assert!(offset.y > 0. && offset.y < 0.35);
        let last = camera;
        FlyMotion::default().step(&mut camera, Vec3::ZERO, 7., 1. / 60.);
        assert_eq!(camera, last);
        camera.projection = Projection::Top;
        let last = camera;
        fly.step(&mut camera, Vec3::X, 7., 1. / 60.);
        assert_eq!(camera, last);
    }

    #[test]
    fn orbit_keeps_its_pivot_while_free_look_keeps_its_eye() {
        let initial = Camera::default();
        let mut camera = initial;
        camera.orbit(Vec2::new(60., 12.));
        assert_eq!(camera.focus, initial.focus);
        assert_eq!(camera.radius, initial.radius);
        assert!(camera.eye().distance(initial.eye()) > 1.);
        let eye = camera.eye();
        camera.pilot_look(Vec2::new(-22., 16.));
        assert!(camera.eye().distance(eye) < 1e-5);
    }

    #[test]
    fn center_ray_tracks_orbit() {
        let mut c = Camera::default();
        c.orbit(Vec2::new(120., 20.));
        assert!(
            c.ray(Vec2::ZERO, 1.25)
                .1
                .dot((c.focus - c.eye()).normalize())
                > 0.9999
        );
    }

    #[test]
    fn cardinal_views_are_finite_and_have_parallel_offset_rays() {
        for projection in Projection::ALL.into_iter().skip(1) {
            let c = Camera {
                projection,
                ..Camera::default()
            };
            let (left, direction) = c.ray(Vec2::new(-0.5, 0.3), 1.7);
            let (right, other) = c.ray(Vec2::new(0.5, -0.3), 1.7);
            assert!(c.vp(1.7).is_finite() && c.vp(1.7).inverse().is_finite());
            assert_eq!(direction, other);
            assert!((left - right).length() > 1.);
            assert!((left - right).dot(direction).abs() < 0.001);
            assert!(direction.dot((c.focus - c.eye()).normalize()) > 0.9999);
        }
    }

    #[test]
    fn bookmarks_round_trip_projection_framing_and_lens_without_altering_shot_cameras() {
        let c = Camera {
            projection: Projection::Right,
            fov_deg: Some(65.),
            ..Camera::default()
        };
        let mark = Bookmark::new(9, c);
        let decoded: Bookmark =
            serde_json::from_str(&serde_json::to_string(&mark).unwrap()).unwrap();
        let view = decoded.restore();
        assert!(decoded.valid());
        assert_eq!(view.projection, Projection::Right);
        assert_eq!(view.fov_deg, c.fov_deg);
        assert_eq!(view.focus, c.focus);
        assert_eq!(
            Camera::from(decoded.camera).projection,
            Projection::Perspective
        );
        assert!(!Bookmark::new(0, c).valid());
    }
}

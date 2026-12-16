use glam::{vec3, Mat4, Vec2, Vec3};

#[derive(Clone, Copy)]
pub struct Camera {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub radius: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            focus: vec3(0., 1.12, 0.),
            yaw: 0.55,
            pitch: 0.46,
            radius: 20.5,
        }
    }
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        self.focus
            + self.radius
                * vec3(
                    self.yaw.sin() * self.pitch.cos(),
                    self.pitch.sin(),
                    self.yaw.cos() * self.pitch.cos(),
                )
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye(), self.focus, Vec3::Y)
    }

    pub fn vp(&self, aspect: f32) -> Mat4 {
        let fov = 2. * (0.505 / aspect.clamp(0.35, 1.30)).atan();
        Mat4::perspective_rh_gl(fov, aspect, 0.03, 3000.) * self.view()
    }

    pub fn ray(&self, point: Vec2, aspect: f32) -> Vec3 {
        let world = self.vp(aspect).inverse().project_point3(point.extend(0.95));
        (world - self.eye()).normalize()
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
    use super::*;
    #[test]
    fn center_ray_tracks_orbit() {
        let mut c = Camera::default();
        c.orbit(Vec2::new(120., 20.));
        assert!(c.ray(Vec2::ZERO, 1.25).dot((c.focus - c.eye()).normalize()) > 0.9999);
    }
}

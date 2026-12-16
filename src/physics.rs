use crate::scene::{Scene, Shape};
use glam::{Mat4, Quat};
use rapier3d::prelude::*;

pub const TICK: f32 = 1.0 / 60.0;

pub struct Simulation {
    pipeline: PhysicsPipeline,
    islands: IslandManager,
    broad: DefaultBroadPhase,
    narrow: NarrowPhase,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    joints: ImpulseJointSet,
    multibody: MultibodyJointSet,
    ccd: CCDSolver,
    handles: Vec<RigidBodyHandle>,
    accumulator: f32,
    pub ticks: u64,
    pub paused: bool,
}

impl Simulation {
    // The editor scene stays untouched. Each Play session owns its runtime transforms.
    pub fn new(scene: &Scene) -> Self {
        let mut bodies = RigidBodySet::new();
        let mut colliders = ColliderSet::new();
        let mut handles = Vec::new();
        for o in &scene.objects {
            let builder = if o.dynamic {
                RigidBodyBuilder::dynamic().ccd_enabled(true)
            } else {
                RigidBodyBuilder::fixed()
            };
            let rotation = o.orientation().to_scaled_axis();
            let body = builder
                .translation(o.position.into())
                .rotation(rotation.to_array().into());
            let handle = bodies.insert(body.build());
            let [x, y, z] = o.size.map(|s| s * 0.5);
            let collider = match o.shape {
                Shape::Sphere => ColliderBuilder::ball(x),
                Shape::Box => ColliderBuilder::cuboid(x, y, z),
            };
            colliders.insert_with_parent(
                collider
                    .friction(o.friction)
                    .restitution(o.restitution)
                    .build(),
                handle,
                &mut bodies,
            );
            handles.push(handle);
        }
        Self {
            bodies,
            colliders,
            handles,
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad: DefaultBroadPhase::new(),
            narrow: NarrowPhase::new(),
            joints: ImpulseJointSet::new(),
            multibody: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            ticks: 0,
            accumulator: 0.0,
            paused: false,
        }
    }

    pub fn tick(&mut self) {
        self.pipeline.step(
            &vector![0., -9.81, 0.],
            &IntegrationParameters {
                dt: TICK,
                ..Default::default()
            },
            &mut self.islands,
            &mut self.broad,
            &mut self.narrow,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.joints,
            &mut self.multibody,
            &mut self.ccd,
            None,
            &(),
            &(),
        );
        self.ticks += 1;
    }

    pub fn advance(&mut self, delta: f32) {
        if self.paused {
            return;
        }
        // Limit catch-up work after a window drag or a long frame.
        self.accumulator += delta.clamp(0., TICK * 6.);
        while self.accumulator >= TICK {
            self.tick();
            self.accumulator -= TICK;
        }
    }

    pub fn model(&self, index: usize, size: [f32; 3]) -> Mat4 {
        let b = &self.bodies[self.handles[index]];
        let p = b.translation();
        let q = b.rotation().quaternion();
        Mat4::from_scale_rotation_translation(
            size.into(),
            Quat::from_xyzw(q.i, q.j, q.k, q.w),
            glam::vec3(p.x, p.y, p.z),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Object;
    use glam::Vec3;

    #[test]
    fn sample_rolls_down_the_ramp_while_fixed_objects_stay_put() {
        let scene = Scene::example();
        let index = |name: &str| scene.objects.iter().position(|o| o.name == name).unwrap();
        let ramp = index("Launch ramp");
        let ball = index("Roller");
        let mut sim = Simulation::new(&scene);
        let model = |s: &Simulation, i: usize| s.model(i, scene.objects[i].size);
        assert!(model(&sim, ramp).abs_diff_eq(scene.objects[ramp].model(), 0.00001));
        for _ in 0..75 {
            sim.tick();
        }
        assert!(model(&sim, ramp).abs_diff_eq(scene.objects[ramp].model(), 0.00001));
        assert!(model(&sim, ball).w_axis.z > scene.objects[ball].position[2] + 0.5);
    }

    #[test]
    fn half_frames_accumulate_and_long_frames_are_bounded() {
        let mut sim = Simulation::new(&Scene::example());
        sim.advance(TICK * 0.5);
        assert_eq!(sim.ticks, 0);
        sim.advance(TICK * 0.5);
        assert_eq!(sim.ticks, 1);
        sim.advance(10.0);
        assert!((6..=7).contains(&sim.ticks));
    }

    #[test]
    fn ball_falls_then_rests_without_editing_scene() {
        let mut scene = Scene::example();
        let mut floor = Object::new(Shape::Box, 1, Vec3::NEG_Y * 0.5);
        floor.dynamic = false;
        scene.objects = vec![floor, Object::new(Shape::Sphere, 2, Vec3::Y * 4.)];
        let mut sim = Simulation::new(&scene);
        sim.paused = true;
        sim.advance(1.);
        assert_eq!(sim.ticks, 0);
        sim.paused = false;
        for _ in 0..240 {
            sim.advance(TICK);
        }
        assert!((sim.model(1, [1.; 3]).w_axis.y - 0.5).abs() < 0.02);
        assert_eq!(scene.objects[1].position[1], 4.);
        assert_eq!(
            Simulation::new(&scene).model(1, [1.; 3]),
            scene.objects[1].model()
        );
    }
}

use crate::{
    scene::{CollisionShape, Object, Scene, Shape},
    stage::{sample_transform, TransformKey, FPS},
    volumes::{self, Volume},
};
use glam::{Mat4, Quat, Vec3};
use rapier3d::{
    na::{Quaternion, UnitQuaternion},
    prelude::*,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const TICK: f32 = 1.0 / 60.0;
const RECENT_CONTACTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContactEvent {
    pub tick: u64,
    pub a: usize,
    pub b: usize,
    pub began: bool,
}

fn physics_pose(rotation: Quat, translation: Vec3) -> Isometry<f32> {
    Isometry::from_parts(
        translation.to_array().into(),
        UnitQuaternion::new_normalize(Quaternion::new(
            rotation.w, rotation.x, rotation.y, rotation.z,
        )),
    )
}

struct BondedCluster {
    body: RigidBodyHandle,
    group: u32,
    break_impulse: f32,
    members: Vec<ClusterMember>,
}

struct ClusterMember {
    object: usize,
    collider: ColliderHandle,
    collider_offset: Isometry<f32>,
}

#[derive(Clone, Copy)]
struct ClusterLink {
    cluster: usize,
    offset: Isometry<f32>,
}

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
    sizes: Vec<Vec3>,
    clusters: Vec<Option<BondedCluster>>,
    cluster_links: Vec<Option<ClusterLink>>,
    tracks: Vec<(RigidBodyHandle, Vec<TransformKey>)>,
    active_contacts: BTreeSet<(usize, usize)>,
    pub recent_contacts: VecDeque<ContactEvent>,
    signal_enabled: Vec<bool>,
    signal_ticks: Vec<Option<u64>>,
    pub contact_starts: u64,
    accumulator: f32,
    pub ticks: u64,
    pub paused: bool,
    gravity_y: f32,
    blueprint_ticks: Vec<crate::blueprint::Command>,
    blueprint_logs: VecDeque<String>,
    runtime_volumes: Vec<(usize, Object)>,
    destroyed: Vec<bool>,
    active_overlaps: BTreeSet<(usize, usize)>,
    trigger_ids: BTreeSet<usize>,
    overlap_handlers: std::collections::HashMap<usize, crate::blueprint::Overlap>,
    names: Vec<String>,
    local_gravity: Vec<Option<f32>>,
}

impl Simulation {
    // The editor scene stays untouched. Each Play session owns its runtime transforms.
    pub fn new(scene: &Scene) -> Self {
        let mut bodies = RigidBodySet::new();
        let mut colliders = ColliderSet::new();
        let mut handles = Vec::new();
        let mut sizes = Vec::new();
        let mut tracks = Vec::new();
        for (index, o) in scene.objects.iter().enumerate() {
            let driven = o.volume.is_none() && o.driven();
            let builder = if driven {
                RigidBodyBuilder::kinematic_position_based()
            } else if o.volume.is_none() && o.dynamic {
                RigidBodyBuilder::dynamic().ccd_enabled(true)
            } else {
                RigidBodyBuilder::fixed()
            };
            let (size, rotation, translation) = if driven {
                o.model_at(Some(0.)).to_scale_rotation_translation()
            } else {
                (o.size.into(), o.orientation(), o.position.into())
            };
            let handle = bodies.insert(
                builder
                    .position(physics_pose(rotation, translation))
                    .build(),
            );
            if driven {
                tracks.push((handle, o.keys.clone()));
            }
            sizes.push(if driven { o.keys[0].size.into() } else { size });
            let [x, y, z] = (sizes[index] * 0.5).to_array();
            let collider = if o.collision_shape == CollisionShape::BoxBounds {
                let (center, half) = CollisionShape::bounds(o.shape, sizes[index]);
                ColliderBuilder::cuboid(half.x, half.y, half.z)
                    .translation(vector![center.x, center.y, center.z])
            } else if let Some(mesh) = &o.fracture_mesh {
                let points: Vec<_> = mesh.vertices().map(|p| p * sizes[index])
                    .map(|p| point![p.x, p.y, p.z]).collect();
                ColliderBuilder::convex_hull(&points).expect("validated closed fracture volume")
            } else {
                match o.shape {
                    Shape::Sphere => ColliderBuilder::ball(x),
                    Shape::Box => ColliderBuilder::cuboid(x, y, z),
                    Shape::SphereOctant | Shape::SphereOctantMirrored => {
                        let points: Vec<_> = crate::mesh_ops::sphere_octant_mesh(
                            o.shape.sphere_octant_sign().unwrap(),
                        )
                        .into_iter()
                        .flatten()
                        .map(|(p, _)| p * sizes[index])
                        .map(|p| point![p.x, p.y, p.z])
                        .collect();
                        // A non-degenerate closed octant scaled by validated positive dimensions.
                        ColliderBuilder::convex_hull(&points).expect("nondegenerate sphere octant")
                    }
                }
            };
            if o.volume
                .is_none_or(|v| matches!(v, Volume::Blocking | Volume::Trigger))
            {
                let is_trigger = o.volume == Some(Volume::Trigger);
                colliders.insert_with_parent(
                    collider
                        .sensor(is_trigger)
                        .active_collision_types(if is_trigger {
                            ActiveCollisionTypes::default() | ActiveCollisionTypes::KINEMATIC_FIXED
                        } else {
                            ActiveCollisionTypes::default()
                        })
                        .user_data(index as u128)
                        .friction(o.friction)
                        .restitution(o.restitution)
                        .build(),
                    handle,
                    &mut bodies,
                );
            }
            handles.push(handle);
        }
        // One body owns the individual solid hulls while bonded. Colliders retain actor
        // identity for contacts and triggers; Rapier never collides a body with itself.
        let mut pending = BTreeMap::<u32, (f32, Vec<usize>)>::new();
        for (index, object) in scene.objects.iter().enumerate() {
            if let Some(bond) = object.fracture_bond.filter(|_| object.dynamic && object.fracture_mesh.is_some()) {
                let (limit, members) = pending.entry(bond.group).or_insert((bond.break_impulse, Vec::new()));
                *limit = limit.min(bond.break_impulse);
                members.push(index);
            }
        }
        let mut clusters = Vec::new();
        let mut cluster_links = vec![None; scene.objects.len()];
        for (group, (break_impulse, objects)) in pending {
            if objects.len() < 2 {
                continue;
            }
            let pivot = *bodies[handles[objects[0]]].position();
            let body = bodies.insert(RigidBodyBuilder::dynamic().position(pivot).ccd_enabled(true).build());
            let mut members = Vec::new();
            for object in objects {
                let individual = handles[object];
                let collider = bodies[individual].colliders()[0];
                let collider_offset = *colliders[collider].position_wrt_parent().unwrap();
                let offset = pivot.inverse() * bodies[individual].position();
                colliders[collider].set_position_wrt_parent(offset * collider_offset);
                colliders.set_parent(collider, Some(body), &mut bodies);
                bodies[individual].set_enabled(false);
                cluster_links[object] = Some(ClusterLink { cluster: clusters.len(), offset });
                members.push(ClusterMember { object, collider, collider_offset });
            }
            bodies[body].recompute_mass_properties_from_colliders(&colliders);
            clusters.push(Some(BondedCluster { body, group, break_impulse, members }));
        }
        if let Some(land) = &scene.landscape {
            let (points, faces) = land.collision_mesh();
            let vertices = points
                .into_iter()
                .map(|v| point![v.x, v.y, v.z])
                .collect();
            colliders.insert(
                ColliderBuilder::trimesh_with_flags(
                    vertices,
                    faces,
                    TriMeshFlags::FIX_INTERNAL_EDGES,
                )
                .user_data(scene.objects.len() as u128)
                .friction(0.65)
                .build(),
            );
        }
        let runtime = scene.blueprints.runtime(&scene.objects);
        let mut sim = Self {
            bodies,
            colliders,
            handles,
            sizes,
            clusters,
            cluster_links,
            tracks,
            active_contacts: BTreeSet::new(),
            recent_contacts: VecDeque::new(),
            signal_enabled: scene.objects.iter().map(|o| o.contact_signal).collect(),
            signal_ticks: vec![None; scene.objects.len()],
            contact_starts: 0,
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
            gravity_y: scene.world_gravity(),
            blueprint_ticks: runtime.tick,
            blueprint_logs: VecDeque::new(),
            runtime_volumes: scene
                .objects
                .iter()
                .cloned()
                .enumerate()
                .filter(|(_, o)| matches!(o.volume, Some(Volume::Physics { .. } | Volume::KillZ)))
                .collect(),
            destroyed: vec![false; scene.objects.len()],
            local_gravity: vec![None; scene.objects.len()],
            active_overlaps: BTreeSet::new(),
            trigger_ids: scene
                .objects
                .iter()
                .enumerate()
                .filter_map(|(i, o)| (o.volume == Some(Volume::Trigger)).then_some(i))
                .collect(),
            overlap_handlers: runtime.overlap,
            names: scene.objects.iter().map(|o| o.name.clone()).collect(),
        };
        for command in &runtime.begin {
            sim.execute_blueprint(command);
        }
        sim
    }

    fn log_runtime(&mut self, message: String) {
        if self.blueprint_logs.len() >= 48 {
            self.blueprint_logs.pop_front();
        }
        self.blueprint_logs.push_back(message);
    }

    fn execute_blueprint(&mut self, command: &crate::blueprint::Command) {
        if command.actor.is_some_and(|i| self.destroyed[i]) {
            return;
        }
        use crate::blueprint::Op;
        match &command.op {
            Op::Print { text } => {
                self.log_runtime(format!("Blueprint | {}: {text}", command.label));
            }
            Op::SetGravity { y } => self.gravity_y = *y,
            Op::Impulse { xyz: [x, y, z] } => {
                if let Some(actor) = command.actor.filter(|&i| i < self.handles.len()) {
                    let impulse = vector![*x, *y, *z];
                    if let Some(link) = self.cluster_links[actor] {
                        let cluster = self.clusters[link.cluster].as_ref().unwrap().body;
                        let point = self.actor_pose(actor).translation.vector.into();
                        self.bodies[cluster].apply_impulse_at_point(impulse, point, true);
                    } else {
                        self.bodies[self.handles[actor]].apply_impulse(impulse, true);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn take_blueprint_logs(&mut self) -> impl Iterator<Item = String> + '_ {
        self.blueprint_logs.drain(..)
    }

    pub fn tick(&mut self) {
        if !self.blueprint_ticks.is_empty() {
            let commands = std::mem::take(&mut self.blueprint_ticks);
            for command in &commands {
                self.execute_blueprint(command);
            }
            self.blueprint_ticks = commands;
        }
        // Sample on the physics clock, not the UI clock. Rapier derives platform
        // velocity from successive targets so contacts can push and carry bodies.
        let frame = (self.ticks + 1) as f32 * (FPS / 60.);
        for (body, track) in &self.tracks {
            if let Some(model) = sample_transform(track, frame) {
                let (_, rotation, translation) = model.to_scale_rotation_translation();
                self.bodies[*body].set_next_kinematic_position(physics_pose(rotation, translation));
            }
        }
        self.apply_local_gravity();
        self.pipeline.step(
            &vector![0., self.gravity_y, 0.],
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
        self.record_contacts();
        let impacts = self.cluster_impacts();
        let kills = self.mark_kill_volume_actors();
        // Trigger overlap policy still excludes killed actors, but the solver's
        // collider handles remain live until all event readers finish.
        self.record_trigger_overlaps();
        for (cluster, impulse) in impacts {
            let group = self.clusters[cluster].as_ref().unwrap().group;
            self.release_cluster(cluster);
            self.log_runtime(format!("Fracture | Bond group {group} broke at {impulse:.2} N·s"));
        }
        for actor in kills {
            // A kill volume remains actor-local, not group-wide.
            if let Some(link) = self.cluster_links[actor] {
                self.release_cluster(link.cluster);
            }
            self.bodies[self.handles[actor]].set_enabled(false);
        }
    }

    pub(crate) fn bonded_group_count(&self) -> usize {
        self.clusters.iter().flatten().count()
    }

    fn actor_pose(&self, index: usize) -> Isometry<f32> {
        if let Some(link) = self.cluster_links[index] {
            let body = self.clusters[link.cluster].as_ref().unwrap().body;
            self.bodies[body].position() * link.offset
        } else {
            *self.bodies[self.handles[index]].position()
        }
    }

    fn cluster_impacts(&self) -> Vec<(usize, f32)> {
        if self.bonded_group_count() == 0 {
            return Vec::new();
        }
        let mut totals = vec![0.; self.clusters.len()];
        for pair in self.narrow.contact_pairs().filter(|pair| pair.has_any_active_contact) {
            let cluster = |handle: ColliderHandle| self.cluster_links
                .get(self.colliders[handle].user_data as usize)
                .and_then(|entry| entry.map(|link| link.cluster));
            let a = cluster(pair.collider1);
            let b = cluster(pair.collider2);
            if a == b {
                continue;
            }
            let impulse = pair.total_impulse_magnitude();
            if impulse.is_finite() {
                for index in a.into_iter().chain(b) {
                    totals[index] += impulse;
                }
            }
        }
        // Don't accumulate resting weight forever. Sum only this fixed step's
        // external normal impulses and process simultaneous breaks in ID order.
        totals.into_iter().enumerate().filter(|&(i, impulse)| {
            self.clusters[i].as_ref().is_some_and(|c| impulse >= c.break_impulse)
        }).collect()
    }

    fn release_cluster(&mut self, id: usize) {
        let cluster = self.clusters[id].take().expect("live bonded cluster");
        let parent = &self.bodies[cluster.body];
        let root_pose = *parent.position();
        let root_center = *parent.center_of_mass();
        let velocity = *parent.linvel();
        let angular = *parent.angvel();
        for member in cluster.members {
            let link = self.cluster_links[member.object].take().unwrap();
            let body = self.handles[member.object];
            let pose = root_pose * link.offset;
            let chunk = &mut self.bodies[body];
            chunk.set_position(pose, false);
            chunk.set_enabled(true);
            self.local_gravity[member.object] = None;

            // A fresh collider handle makes the broad-phase reconsider all
            // sibling pairs that were excluded when they shared the same body.
            let mut collider = self.colliders.remove(member.collider, &mut self.islands, &mut self.bodies, false)
                .expect("bonded chunk owns its live collider");
            collider.set_position_wrt_parent(member.collider_offset);
            collider.set_position(pose * member.collider_offset);
            self.colliders.insert_with_parent(collider, body, &mut self.bodies);
            let chunk = &mut self.bodies[body];
            chunk.recompute_mass_properties_from_colliders(&self.colliders);
            let center = *chunk.center_of_mass();
            chunk.set_linvel(velocity + angular.cross(&(center - root_center)), true);
            chunk.set_angvel(angular, true);
        }
        self.bodies[cluster.body].set_enabled(false);
    }

    fn apply_local_gravity(&mut self) {
        for index in 0..self.handles.len() {
            let (handle, position) = if let Some(link) = self.cluster_links[index] {
                let cluster = self.clusters[link.cluster].as_ref().unwrap();
                // A bonded group enters the gravity volume as one body, at its mass center.
                if cluster.members[0].object != index {
                    continue;
                }
                let b = &self.bodies[cluster.body];
                (cluster.body, Vec3::from_array(b.center_of_mass().coords.into()))
            } else {
                let handle = self.handles[index];
                let b = &self.bodies[handle];
                if self.destroyed[index] || !b.is_dynamic() {
                    continue;
                }
                (handle, Vec3::from_array((*b.translation()).into()))
            };
            let chosen = self.runtime_volumes.iter().rev().find_map(|(_, v)| match v.volume {
                Some(Volume::Physics { gravity_y }) if volumes::contains(v, position) => Some(gravity_y),
                _ => None,
            });
            if chosen == self.local_gravity[index] && chosen.is_none() {
                continue;
            }
            let b = &mut self.bodies[handle];
            if chosen != self.local_gravity[index] {
                b.set_gravity_scale(if chosen.is_some() { 0. } else { 1. }, true);
                b.wake_up(true);
                self.local_gravity[index] = chosen;
            }
            if let Some(g) = chosen.filter(|&g| g != 0. && !b.is_sleeping()) {
                let delta = g * b.mass() * TICK;
                b.apply_impulse(vector![0., delta, 0.], false);
            }
        }
    }

    fn mark_kill_volume_actors(&mut self) -> Vec<usize> {
        let mut kills = Vec::new();
        if !self.runtime_volumes.iter().any(|(_, v)| v.volume == Some(Volume::KillZ)) {
            return kills;
        }
        for index in 0..self.handles.len() {
            let handle = self.handles[index];
            if self.destroyed[index] || !self.bodies[handle].is_dynamic() {
                continue;
            }
            let pos = Vec3::from_array(self.actor_pose(index).translation.vector.into());
            if let Some((volume_index, _)) = self.runtime_volumes.iter().find(|(_, v)| {
                v.volume == Some(Volume::KillZ) && volumes::contains(v, pos)
            }) {
                let message = format!(
                    "Volume | {} despawned {} for this Play session",
                    self.names[*volume_index], self.names[index]
                );
                self.destroyed[index] = true;
                kills.push(index);
                self.log_runtime(message);
            }
        }
        kills
    }

    fn record_trigger_overlaps(&mut self) {
        if self.trigger_ids.is_empty() {
            return;
        }
        let current: BTreeSet<_> = self
            .narrow
            .intersection_pairs()
            .filter_map(|(a, b, overlaps)| {
                if !overlaps {
                    return None;
                }
                let (a, b) = (
                    self.colliders[a].user_data as usize,
                    self.colliders[b].user_data as usize,
                );
                let (trigger, other) = if self.trigger_ids.contains(&a) {
                    (a, b)
                } else if self.trigger_ids.contains(&b) {
                    (b, a)
                } else {
                    return None;
                };
                let &handle = self.handles.get(other)?;
                (!self.destroyed[other]
                    && (self.bodies[handle].is_dynamic() || self.bodies[handle].is_kinematic()))
                .then_some((trigger, other))
            })
            .collect();
        let transitions: Vec<_> = self
            .active_overlaps
            .difference(&current)
            .map(|&(v, a)| (v, a, false))
            .chain(
                current
                    .difference(&self.active_overlaps)
                    .map(|&(v, a)| (v, a, true)),
            )
            .collect();
        for (trigger, actor, began) in transitions {
            self.log_runtime(format!(
                "Volume | {} {} {}",
                self.names[actor],
                if began { "entered" } else { "left" },
                self.names[trigger]
            ));
            if let Some(handlers) = self.overlap_handlers.get(&actor) {
                let commands = if began {
                    &handlers.begin
                } else {
                    &handlers.end
                }
                .clone();
                for command in &commands {
                    self.execute_blueprint(command);
                }
            }
        }
        self.active_overlaps = current;
    }

    pub fn is_destroyed(&self, index: usize) -> bool {
        self.destroyed.get(index).copied().unwrap_or(false)
    }

    fn record_contacts(&mut self) {
        let current: BTreeSet<_> = self
            .narrow
            .contact_pairs()
            .filter(|pair| pair.has_any_active_contact)
            .map(|pair| {
                let a = self.colliders[pair.collider1].user_data as usize;
                let b = self.colliders[pair.collider2].user_data as usize;
                (a.min(b), a.max(b))
            })
            .collect();
        let transitions = self
            .active_contacts
            .difference(&current)
            .map(|&(a, b)| (a, b, false))
            .chain(
                current
                    .difference(&self.active_contacts)
                    .map(|&(a, b)| (a, b, true)),
            );
        for (a, b, began) in transitions {
            if began {
                self.contact_starts += 1;
                for index in [a, b] {
                    if self.signal_enabled.get(index).copied().unwrap_or(false)
                        && self.signal_ticks[index].is_none()
                    {
                        self.signal_ticks[index] = Some(self.ticks);
                    }
                }
            }
            if self.recent_contacts.len() == RECENT_CONTACTS {
                self.recent_contacts.pop_front();
            }
            self.recent_contacts.push_back(ContactEvent {
                tick: self.ticks,
                a,
                b,
                began,
            });
        }
        self.active_contacts = current;
    }

    pub fn signal_tick(&self, index: usize) -> Option<u64> {
        self.signal_ticks[index]
    }

    pub fn active_signals(&self) -> usize {
        self.signal_ticks
            .iter()
            .filter(|value| value.is_some())
            .count()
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

    pub fn model(&self, index: usize) -> Mat4 {
        let pose = self.actor_pose(index);
        let p = pose.translation.vector;
        let q = pose.rotation.quaternion();
        Mat4::from_scale_rotation_translation(
            self.sizes[index],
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
    fn blocking_volume_is_solid_and_local_gravity_only_affects_bodies_inside() {
        let mut scene = Scene::example();
        scene.landscape = None;
        let mut platform = Volume::Blocking.make(1, Vec3::NEG_Y);
        platform.size = [4., 2., 4.];
        let gravity = Volume::Physics { gravity_y: 0. }.make(2, Vec3::new(10., 5., 0.));
        scene.objects = vec![
            platform,
            gravity,
            Object::new(Shape::Sphere, 3, Vec3::Y * 4.),
            Object::new(Shape::Sphere, 4, Vec3::new(10., 5., 0.)),
            Object::new(Shape::Sphere, 5, Vec3::new(20., 5., 0.)),
        ];
        let json = serde_json::to_string(&scene).unwrap();
        let reopened = Scene::parse(&json).unwrap();
        let mut sim = Simulation::new(&reopened);
        for _ in 0..180 {
            sim.tick();
        }
        assert!((sim.model(2).w_axis.y - 0.5).abs() < 0.06);
        assert!((sim.model(3).w_axis.y - 5.).abs() < 1e-5);
        assert!(sim.model(4).w_axis.y < 0.);
        assert!(sim.bodies[sim.handles[1]].colliders().is_empty());
        assert_eq!(serde_json::to_string(&reopened).unwrap(), json);
    }

    #[test]
    fn trigger_emits_blueprints_once_per_entry_and_exit_then_kill_volume_despawns_runtime_only() {
        use crate::blueprint::{Kind, Op};
        let mut scene = Scene::example();
        scene.landscape = None;
        let mut trigger = Volume::Trigger.make(1, Vec3::new(0., 2., 0.));
        trigger.size = [4., 1., 4.];
        let mut kill = Volume::KillZ.make(2, Vec3::new(0., -3., 0.));
        kill.size = [4., 2., 4.];
        let mut ball = Object::new(Shape::Sphere, 3, Vec3::new(0., 4., 0.));
        let class = scene
            .blueprints
            .create("VolumeActor", Kind::Actor, None)
            .unwrap();
        ball.blueprint = Some(class);
        scene.objects = vec![trigger, kill, ball];
        let graph = &mut scene.blueprints.classes[0].graph;
        for (op, msg) in [
            (Op::BeginOverlap, "Begin marker"),
            (Op::EndOverlap, "End marker"),
        ] {
            let event = graph.add(op, [32., 50.]);
            let print = graph.add(Op::Print { text: msg.into() }, [300., 50.]);
            graph.connect(event, print).unwrap();
        }
        let data = serde_json::to_string(&scene).unwrap();
        let scene = Scene::parse(&data).unwrap();
        let mut sim = Simulation::new(&scene);
        let mut log = Vec::new();
        for _ in 0..150 {
            sim.tick();
            log.extend(sim.take_blueprint_logs());
        }
        for text in ["entered", "left", "Begin marker", "End marker", "despawned"] {
            assert_eq!(
                log.iter().filter(|line| line.contains(text)).count(),
                1,
                "{text}: {log:?}"
            );
        }
        assert!(sim.is_destroyed(2));
        assert!(!sim.is_destroyed(0));
        assert_eq!(serde_json::to_string(&scene).unwrap(), data);
        assert!(!Simulation::new(&scene).is_destroyed(2));
    }

    #[test]
    fn saved_world_gravity_drives_rapier_and_defaults_for_old_levels() {
        let mut scene = Scene::example();
        assert_eq!(scene.world_gravity(), -9.81);
        scene.objects = vec![Object::new(Shape::Sphere, 1, Vec3::new(0.,10.,0.))];
        scene.gravity_y = Some(5.);
        let scene = Scene::parse(&serde_json::to_string(&scene).unwrap()).unwrap();
        let mut sim = Simulation::new(&scene);
        for _ in 0..15 { sim.tick(); }
        assert!(sim.model(0).w_axis.y > 10.1);
    }

    #[test]
    fn mesh_collision_override_round_trips_to_the_rapier_shape() {
        let mut scene = Scene::example();
        let mut sphere = Object::new(Shape::Sphere, 1, Vec3::new(0., 4., 0.));
        sphere.size = [2.; 3];
        scene.objects = vec![sphere];
        let auto = Simulation::new(&scene);
        assert_eq!(
            auto.colliders[auto.bodies[auto.handles[0]].colliders()[0]]
                .shape()
                .as_ball()
                .unwrap()
                .radius,
            1.
        );
        scene.objects[0].collision_shape = CollisionShape::BoxBounds;
        let reopened = Scene::parse(&serde_json::to_string(&scene).unwrap()).unwrap();
        let bounds = Simulation::new(&reopened);
        let collider = &bounds.colliders[bounds.bodies[bounds.handles[0]].colliders()[0]];
        assert_eq!(
            collider.shape().as_cuboid().unwrap().half_extents,
            vector![1., 1., 1.]
        );
        assert_eq!(bounds.model(0), auto.model(0));
    }

    #[test]
    fn sample_rolls_down_the_ramp_while_fixed_objects_stay_put() {
        let scene = Scene::example();
        let index = |name: &str| scene.objects.iter().position(|o| o.name == name).unwrap();
        let ramp = index("Launch ramp");
        let ball = index("Roller");
        let mut sim = Simulation::new(&scene);
        let model = |s: &Simulation, i: usize| s.model(i);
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
    fn motion_lab_pushes_the_ball_and_restarts_with_identical_contacts() {
        let scene = Scene::motion_lab();
        let indices = |name: &str| scene.objects.iter().position(|o| o.name == name).unwrap();
        let pusher = indices("Keyed Pusher");
        let ball = indices("Orange Ball");
        let beacon = indices("Contact Beacon");
        let before = serde_json::to_string(&scene).unwrap();
        let run = || {
            let mut sim = Simulation::new(&scene);
            assert_eq!(sim.signal_tick(beacon), None);
            assert!(sim
                .model(pusher)
                .abs_diff_eq(scene.objects[pusher].model_at(Some(0.)), 1e-5));
            let mut began = Vec::new();
            for _ in 0..300 {
                sim.tick();
                began.extend(
                    sim.recent_contacts
                        .iter()
                        .filter(|e| e.tick == sim.ticks && e.began)
                        .copied(),
                );
                if sim.ticks == 105 {
                    let expected = scene.objects[pusher].model_at(Some(105. * FPS / 60.));
                    assert!(sim.model(pusher).abs_diff_eq(expected, 1e-4));
                }
            }
            assert!(sim.model(ball).w_axis.x > 1.0);
            let tick = sim
                .signal_tick(beacon)
                .expect("the ball should make the beacon light up");
            assert!((35..=230).contains(&tick));
            let hits: Vec<_> = began
                .into_iter()
                .filter(|e| (e.a, e.b) == (ball, beacon))
                .collect();
            assert!(!hits.is_empty());
            assert_eq!(hits[0].tick, tick);
            assert_eq!(sim.active_signals(), 1);
            assert!(sim.recent_contacts.len() <= RECENT_CONTACTS);
            println!(
                "Motion Lab: receiver activated at tick {tick} ({:.2}s)",
                tick as f32 * TICK
            );
            (
                tick,
                hits,
                sim.model(ball),
                sim.model(pusher),
                sim.contact_starts,
            )
        };
        assert_eq!(run(), run());
        assert_eq!(serde_json::to_string(&scene).unwrap(), before);
    }

    #[test]
    fn kinematic_single_key_starts_with_its_pose_and_dimensions() {
        let mut scene = Scene::motion_lab();
        let pusher = &mut scene.objects[0];
        pusher.keys.truncate(1);
        let key = &mut pusher.keys[0];
        key.frame = 30;
        key.position = [-4., 2.5, 1.];
        key.rotation = [0., 45., 0.];
        key.size = [0.8, 1.2, 1.5];
        let expected = pusher.model_at(Some(30.));
        scene.validate().unwrap();
        let mut sim = Simulation::new(&scene);
        assert!(sim.model(0).abs_diff_eq(expected, 1e-5));
        for _ in 0..100 {
            sim.tick();
        }
        assert!(sim.model(0).abs_diff_eq(expected, 1e-5));
        let mut key = scene.objects[0].keys[0];
        key.frame = 40;
        key.size[0] += 0.1;
        scene.objects[0].keys.push(key);
        assert!(scene.validate().is_err());
    }

    #[test]
    fn fracture_pieces_are_dynamic_and_fall_on_the_landscape() {
        let mut scene = Scene::landscape_lab();
        let original = scene.objects.remove(0);
        let pieces = crate::mesh_ops::fracture_box(&original, [2; 3]).unwrap();
        assert_eq!(pieces.len(), 8);
        assert!(pieces.iter().all(|o| o.dynamic));
        scene.objects = pieces;
        scene.validate().unwrap();
        let mut sim = Simulation::new(&scene);
        let initial = sim.model(0).w_axis.y;
        for _ in 0..150 {
            sim.tick();
        }
        assert!(sim.model(0).w_axis.y < initial - 0.8);
        assert!(sim.contact_starts > 0);
    }

    #[test]
    fn voronoi_solid_fragments_have_own_mass_and_repeatable_impact() {
        let mut scene = Scene::example();
        let mut floor = Object::new(Shape::Box, 0, Vec3::NEG_Y * 0.5);
        floor.size = [32., 1., 32.];
        floor.dynamic = false;
        let mut source = Object::new(Shape::Box, 1, Vec3::Y * 4.);
        source.size = [3.4, 2.8, 3.2];
        source.rotation = [18., 34., -21.];
        source.restitution = 0.15;
        scene.objects = vec![floor];
        scene.objects.extend(crate::mesh_ops::fracture_voronoi(&source, 12, 19).unwrap());
        assert!(scene.validate().is_ok());
        let mut sim = Simulation::new(&scene);
        assert_eq!(sim.colliders.iter().filter(|(_, c)| c.shape().as_convex_polyhedron().is_some()).count(), 12);
        let mass: f32 = sim.handles.iter().skip(1).map(|id| sim.bodies[*id].mass()).sum();
        assert!((mass - source.size.iter().product::<f32>()).abs() < 0.002, "mass is {mass}");
        let start = (1..13).map(|i| sim.model(i)).collect::<Vec<_>>();
        for _ in 0..180 { sim.tick(); }
        let landed = (1..13).map(|i| sim.model(i)).collect::<Vec<_>>();
        assert!(sim.contact_starts >= 12);
        assert!(landed.iter().all(|model| (0.04..2.0).contains(&model.w_axis.y)));
        assert!(landed.iter().zip(&start).filter(|(end, begin)| {
            glam::Vec2::new(end.w_axis.x - begin.w_axis.x, end.w_axis.z - begin.w_axis.z).length() > 0.2
        }).count() >= 6, "the body pieces should drift apart on oblique impact");
        let mut replay = Simulation::new(&scene);
        assert_eq!(start, (1..13).map(|i| replay.model(i)).collect::<Vec<_>>());
        for _ in 0..180 { replay.tick(); }
        assert_eq!(landed, (1..13).map(|i| replay.model(i)).collect::<Vec<_>>());
    }

    fn bonded_test_scene(limit: f32) -> Scene {
        let mut scene = Scene::example();
        scene.landscape = None;
        let mut floor = Object::new(Shape::Box, 0, Vec3::NEG_Y * 0.5);
        floor.size = [32., 1., 32.];
        floor.dynamic = false;
        let mut source = Object::new(Shape::Box, 1, Vec3::Y * 4.);
        source.size = [3.4, 2.8, 3.2];
        source.rotation = [18., 34., -21.];
        source.restitution = 0.15;
        scene.objects = vec![floor];
        scene.objects.extend(crate::mesh_ops::fracture_voronoi(&source, 12, 19).unwrap());
        for shard in &mut scene.objects[1..] {
            shard.fracture_bond = Some(crate::fracture_mesh::Bond {
                group: 7,
                break_impulse: limit,
            });
        }
        scene.validate().unwrap();
        scene
    }

    #[test]
    fn bonded_cluster_falls_as_a_solid_before_releasing_on_impact() {
        let scene = bonded_test_scene(45.);
        let saved = scene.clone();
        let mut sim = Simulation::new(&scene);
        assert_eq!(sim.bonded_group_count(), 1);
        let body = sim.clusters[0].as_ref().unwrap().body;
        assert_eq!(sim.bodies[body].colliders().len(), 12);
        assert!((sim.bodies[body].mass()-3.4*2.8*3.2).abs()<0.002);
        let before = (1..13).map(|i| sim.model(1).inverse() * sim.model(i)).collect::<Vec<_>>();
        for _ in 0..12 { sim.tick(); }
        assert_eq!(sim.bonded_group_count(), 1);
        assert!(sim.model(1).w_axis.y < scene.objects[1].position[1] - 0.15);
        assert!((1..13).all(|i| (sim.model(1).inverse()*sim.model(i)).abs_diff_eq(before[i - 1],1e-5)));
        let broken_at = (13..=180).find(|_| { sim.tick(); sim.bonded_group_count() == 0 }).unwrap();
        assert!((15..65).contains(&broken_at), "broke at {broken_at}");
        assert!(sim.take_blueprint_logs().any(|message| message.contains("Bond group 7 broke")));
        assert!(sim.handles[1..].iter().all(|h| sim.bodies[*h].is_enabled() && sim.bodies[*h].colliders().len()==1));
        for _ in broken_at+1..=180 { sim.tick(); }
        assert!(sim.contact_starts >= 12);
        let after = (1..13).map(|i| sim.model(i)).collect::<Vec<_>>();
        assert!(after.iter().all(|m| (0.02..2.5).contains(&m.w_axis.y)));
        let mut restart = Simulation::new(&scene);
        assert_eq!(restart.bonded_group_count(),1);
        for _ in 0..180 { restart.tick(); }
        assert_eq!(after,(1..13).map(|i|restart.model(i)).collect::<Vec<_>>());
        assert_eq!(scene,saved);
    }

    #[test]
    fn bonded_cluster_can_rest_without_accumulating_damage_and_singleton_is_free() {
        let mut scene = bonded_test_scene(crate::fracture_mesh::MAX_BREAK_IMPULSE);
        let mut sim = Simulation::new(&scene);
        for _ in 0..600 { sim.tick(); }
        assert_eq!(sim.bonded_group_count(),1);
        assert!(sim.contact_starts > 0);
        let high = sim.model(1).w_axis.y;
        assert!((0.05..3.0).contains(&high), "height={high}");
        for shard in &mut scene.objects[2..] { shard.fracture_bond = None; }
        assert_eq!(Simulation::new(&scene).bonded_group_count(),0);
    }

    #[test]
    fn bonded_cluster_release_preserves_transforms_and_rigid_body_momentum() {
        let scene = bonded_test_scene(45.);
        let mut sim = Simulation::new(&scene);
        let body = sim.clusters[0].as_ref().unwrap().body;
        let parent = &mut sim.bodies[body];
        parent.set_position(physics_pose(Quat::from_rotation_y(0.9), Vec3::new(4., -1., 5.)), true);
        parent.set_linvel(vector![1., -4., 0.8], true);
        parent.set_angvel(vector![0.4, 2.1, 1.3], true);
        let velocity = *parent.linvel();
        let angular = *parent.angvel();
        let center = *parent.center_of_mass();
        let mass = parent.mass();
        let before = (1..13).map(|i|sim.model(i)).collect::<Vec<_>>();
        sim.release_cluster(0);
        let mut momentum = vector![0., 0., 0.];
        for (i, h) in sim.handles.iter().copied().enumerate().skip(1) {
            let b = &sim.bodies[h];
            assert_eq!(before[i-1],sim.model(i));
            assert_eq!(*b.angvel(),angular);
            let expected = velocity + angular.cross(&(b.center_of_mass() - center));
            assert!((b.linvel() - expected).norm() < 1e-5);
            assert_eq!(b.colliders().len(),1);
            let coll = &sim.colliders[b.colliders()[0]];
            assert_eq!(coll.user_data as usize,i);
            assert_eq!(coll.position(),b.position());
            assert!(coll.shape().as_convex_polyhedron().is_some());
            momentum += b.linvel() * b.mass();
        }
        assert!((momentum - velocity*mass).norm() < 0.001);
    }

    #[test]
    fn bonded_cluster_kill_volume_only_removes_the_intersecting_shard() {
        let mut scene = bonded_test_scene(crate::fracture_mesh::MAX_BREAK_IMPULSE);
        scene.gravity_y = Some(0.);
        let position = Vec3::from(scene.objects[1].position);
        let mut kill = Volume::KillZ.make(13, position);
        kill.size = [0.16; 3];
        scene.objects.push(kill);
        let mut sim = Simulation::new(&scene);
        sim.tick();
        assert_eq!(sim.bonded_group_count(), 0);
        assert!(sim.is_destroyed(1));
        assert!(!sim.bodies[sim.handles[1]].is_enabled());
        assert!((2..13).all(|i| !sim.is_destroyed(i) && sim.bodies[sim.handles[i]].is_enabled()));
        assert!(sim.take_blueprint_logs().any(|log| log.contains("despawned")));
        for _ in 0..20 {
            sim.tick(); // No stale collider handles after the group releases.
        }
    }

    #[test]
    fn sphere_shards_own_convex_colliders_and_fall_onto_a_floor() {
        let mut scene = Scene::example();
        let mut floor = Object::new(Shape::Box, 0, Vec3::NEG_Y * 0.5);
        floor.size = [30., 1., 30.];
        floor.dynamic = false;
        let mut sphere = Object::new(Shape::Sphere, 1, Vec3::Y * 4.);
        sphere.rotation = [23., 47., 12.];
        scene.objects = vec![floor];
        scene
            .objects
            .extend(crate::mesh_ops::fracture_sphere(&sphere).unwrap());
        scene.validate().unwrap();
        let mut sim = Simulation::new(&scene);
        assert_eq!(
            sim.colliders
                .iter()
                .filter(|(_, c)| c.shape().as_convex_polyhedron().is_some())
                .count(),
            8
        );
        for _ in 0..180 {
            sim.tick();
        }
        assert!(sim.contact_starts >= 8);
        for index in 1..9 {
            let y = sim.model(index).w_axis.y;
            assert!((0.04..2.).contains(&y), "shard {index} height {y}");
        }
    }

    #[test]
    fn landscape_collider_matches_sculpted_surface() {
        let mut scene = Scene::motion_lab();
        let mut land = crate::landscape::Landscape::default();
        field_raise(&mut land);
        let h = land.height(glam::Vec2::ZERO).unwrap();
        scene.landscape = Some(land);
        let mut ball = Object::new(Shape::Sphere, 1, Vec3::Y * 6.);
        ball.contact_signal = true;
        scene.objects = vec![ball];
        let mut sim = Simulation::new(&scene);
        for _ in 0..245 {
            sim.tick();
        }
        assert!((sim.model(0).w_axis.y - h - 0.5).abs() < 0.06);
        assert!(sim.signal_tick(0).is_some());
        fn field_raise(land: &mut crate::landscape::Landscape) {
            land.dab(
                crate::landscape::Brush::Raise,
                glam::Vec2::ZERO,
                11.,
                2.,
                0.,
            );
            land.dab(
                crate::landscape::Brush::Flatten,
                glam::Vec2::ZERO,
                3.,
                1.,
                1.4,
            );
        }
    }

    #[test]
    fn resized_landscape_collider_exists_outside_legacy_terrain_bounds() {
        let mut scene = Scene::motion_lab();
        let mut land = crate::landscape::Landscape::default();
        land.size_m = 96.;
        land.components = 8;
        let center = glam::Vec2::new(33., 9.);
        land.dab(crate::landscape::Brush::Flatten, center, 7., 4., 1.4);
        let h = land.height(center).unwrap();
        scene.landscape = Some(land);
        let ball = Object::new(Shape::Sphere, 1, Vec3::new(center.x, 6., center.y));
        scene.objects = vec![ball];
        let mut sim = Simulation::new(&scene);
        for _ in 0..245 {
            sim.tick();
        }
        assert!((sim.model(0).w_axis.y - h - 0.5).abs() < 0.06);
    }

    #[test]
    fn resting_contact_is_not_reemitted_on_every_tick() {
        let mut scene = Scene::motion_lab();
        scene.objects[2].contact_signal = false;
        scene.objects[3].contact_signal = true;
        let deck = 3;
        let ball = 1;
        scene.objects[0].animate_in_physics = false;
        let mut sim = Simulation::new(&scene);
        let mut begins = Vec::new();
        for _ in 0..140 {
            sim.tick();
            begins.extend(
                sim.recent_contacts
                    .iter()
                    .filter(|e| e.tick == sim.ticks && e.began && (e.a, e.b) == (ball, deck))
                    .copied(),
            );
        }
        assert_eq!(begins.len(), 1);
        assert_eq!(sim.signal_tick(deck), Some(begins[0].tick));
        sim.paused = true;
        sim.advance(1.);
        assert_eq!(sim.ticks, 140);
        sim.tick();
        assert_eq!(sim.ticks, 141);
        assert_eq!(sim.signal_tick(deck), Some(begins[0].tick));
        assert_eq!(Simulation::new(&scene).signal_tick(deck), None);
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
        assert!((sim.model(1).w_axis.y - 0.5).abs() < 0.02);
        assert_eq!(scene.objects[1].position[1], 4.);
        assert_eq!(Simulation::new(&scene).model(1), scene.objects[1].model());
    }
}

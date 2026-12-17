use crate::{
    camera::SavedCamera,
    stage::{self, Lighting, TransformKey, MAX_FRAME},
};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};

pub const EXAMPLE: &str = include_str!("../scenes/drop-yard.json");
pub const LIMIT: usize = 256;

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Box,
    Sphere,
    #[serde(rename = "sphere_octant")]
    SphereOctant,
    #[serde(rename = "sphere_octant_mirrored")]
    SphereOctantMirrored,
}

impl Shape {
    pub fn sphere_octant_sign(self) -> Option<Vec3> {
        match self {
            Self::SphereOctant => Some(Vec3::ONE),
            Self::SphereOctantMirrored => Some(Vec3::new(-1., 1., 1.)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollisionShape {
    #[default]
    Automatic,
    BoxBounds,
}

impl CollisionShape {
    fn is_automatic(&self) -> bool { *self == Self::Automatic }
    pub fn label(self, shape: Shape) -> &'static str {
        match (self, shape) {
            (Self::BoxBounds, _) | (_, Shape::Box) => "Box",
            (_, Shape::Sphere) => "Sphere",
            _ => "Convex hull",
        }
    }

    pub fn bounds(shape: Shape, size: Vec3) -> (Vec3, Vec3) {
        shape.sphere_octant_sign().map_or((Vec3::ZERO, size * 0.5), |sign| {
            (sign * size * (0.25 - crate::mesh_ops::OCTANT_ORIGIN), size * 0.25)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub name: String,
    pub shape: Shape,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub size: [f32; 3],
    pub color: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<crate::material::Graph>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fracture_mesh: Option<Arc<crate::fracture_mesh::Mesh>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fracture_bond: Option<crate::fracture_mesh::Bond>,
    pub dynamic: bool,
    #[serde(default, skip_serializing_if = "CollisionShape::is_automatic")]
    pub collision_shape: CollisionShape,
    #[serde(default, skip_serializing_if = "is_false")]
    pub animate_in_physics: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub contact_signal: bool,
    pub friction: f32,
    pub restitution: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<crate::volumes::Volume>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<TransformKey>,
}

impl Object {
    pub fn new(shape: Shape, index: usize, position: Vec3) -> Self {
        Self {
            name: format!("{shape:?} {index:02}"),
            shape,
            position: position.to_array(),
            rotation: [0.; 3],
            size: [1.; 3],
            color: if shape == Shape::Sphere {
                [255, 94, 43]
            } else {
                [100, 200, 182]
            },
            material: None,
            fracture_mesh: None,
            fracture_bond: None,
            dynamic: true,
            collision_shape: CollisionShape::default(),
            animate_in_physics: false,
            contact_signal: false,
            friction: 0.55,
            restitution: 0.3,
            blueprint: None,
            volume: None,
            keys: Vec::new(),
        }
    }

    pub fn driven(&self) -> bool {
        self.animate_in_physics && !self.dynamic && !self.keys.is_empty()
    }

    pub fn valid_driven_track(&self) -> bool {
        !self.animate_in_physics
            || (!self.dynamic
                && self
                    .keys
                    .first()
                    .is_none_or(|first| self.keys.iter().all(|key| key.size == first.size)))
    }

    pub fn orientation(&self) -> Quat {
        stage::orientation(self.rotation)
    }

    pub fn material_surface(&self) -> Option<crate::material::Surface> {
        self.material.as_ref()?.surface(self.color).ok()
    }

    pub fn model(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.size.into(),
            self.orientation(),
            self.position.into(),
        )
    }

    pub fn set_key(&mut self, frame: u32) {
        let key = TransformKey {
            frame,
            position: self.position,
            rotation: self.rotation,
            size: self.size,
            easing: stage::KeyEasing::Linear,
        };
        match self.keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(i) => {
                self.keys[i] = TransformKey {
                    easing: self.keys[i].easing,
                    ..key
                }
            }
            Err(i) => self.keys.insert(i, key),
        }
    }

    pub fn model_at(&self, preview_frame: Option<f32>) -> Mat4 {
        preview_frame
            .and_then(|frame| stage::sample_transform(&self.keys, frame))
            .unwrap_or_else(|| self.model())
    }

    // Transform the ray without normalizing it, preserving world-space distances.
    pub fn hit(&self, origin: Vec3, direction: Vec3, preview_frame: Option<f32>) -> Option<f32> {
        let inverse = self.model_at(preview_frame).inverse();
        let p = inverse.transform_point3(origin);
        let v = inverse.transform_vector3(direction);
        let (near, far) = if let Some(mesh) = &self.fracture_mesh {
            mesh.ray_interval(p, v)?
        } else { match self.shape {
            Shape::Box => {
                let mut near = f32::NEG_INFINITY;
                let mut far = f32::INFINITY;
                for axis in 0..3 {
                    if v[axis].abs() < 1e-8 {
                        if p[axis].abs() > 0.5 {
                            return None;
                        }
                        continue;
                    }
                    let a = (-0.5 - p[axis]) / v[axis];
                    let b = (0.5 - p[axis]) / v[axis];
                    near = near.max(a.min(b));
                    far = far.min(a.max(b));
                }
                (near, far)
            }
            Shape::Sphere | Shape::SphereOctant | Shape::SphereOctantMirrored => {
                let sign = self.shape.sphere_octant_sign();
                let p = p + sign.unwrap_or(Vec3::ZERO) * crate::mesh_ops::OCTANT_ORIGIN;
                let a = v.length_squared();
                let b = p.dot(v);
                let delta = b * b - a * (p.length_squared() - 0.25);
                if delta < 0. {
                    return None;
                }
                let (mut near, mut far) = ((-b - delta.sqrt()) / a, (-b + delta.sqrt()) / a);
                if let Some(sign) = sign {
                    let (p, d) = (p * sign, v * sign);
                    for axis in 0..3 {
                        if d[axis].abs() < 1e-8 {
                            if p[axis] < 0. {
                                return None;
                            }
                        } else if d[axis] > 0. {
                            near = near.max(-p[axis] / d[axis]);
                        } else {
                            far = far.min(-p[axis] / d[axis]);
                        }
                    }
                }
                (near, far)
            }
        }};
        (near <= far && far >= 0.).then_some(near.max(0.))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub version: u32,
    pub name: String,
    pub objects: Vec<Object>,
    #[serde(default, skip_serializing_if = "crate::blueprint::Library::is_default")]
    pub blueprints: crate::blueprint::Library,
    #[serde(default, skip_serializing_if = "Lighting::is_default")]
    pub lighting: Lighting,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_camera: Option<SavedCamera>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bookmarks: Vec<crate::camera::Bookmark>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub camera_keys: Vec<crate::camera_track::CameraKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rig: Option<crate::rig::Rig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landscape: Option<crate::landscape::Landscape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gravity_y: Option<f32>,
}

impl Scene {
    pub fn example() -> Self {
        Self::parse(EXAMPLE).expect("embedded example must be valid")
    }

    pub fn world_gravity(&self) -> f32 { self.gravity_y.unwrap_or(-9.81) }

    pub fn camera_at(&self, frame: f32) -> Option<SavedCamera> {
        crate::camera_track::sample_camera(&self.camera_keys, frame).or(self.shot_camera)
    }

    pub fn animation_lab() -> Self {
        use crate::{camera::Camera, camera_track::set_camera_key, rig::Rig, stage::KeyEasing};
        let mut scene = Self::example();
        scene.name = "Animation Lab".into();
        let mut floor = Object::new(Shape::Box, 1, Vec3::NEG_Y * 0.3);
        floor.name = "Stage".into();
        floor.size = [14., 0.6, 10.];
        floor.dynamic = false;
        floor.color = [85, 99, 115];
        let mut marker = Object::new(Shape::Box, 2, Vec3::new(-2.2, 0.6, 0.4));
        marker.name = "Animated prop".into();
        marker.dynamic = false;
        marker.set_key(0);
        marker.keys[0].easing = KeyEasing::EaseInOut;
        marker.position = [2.1, 1.05, 0.4];
        marker.rotation = [0., 100., 0.];
        marker.set_key(60);
        marker.position = marker.keys[0].position;
        marker.rotation = marker.keys[0].rotation;
        scene.objects = vec![marker, floor];
        let mut rig = Rig::practice();
        rig.position = [0., 0., -1.4];
        if let Some(joint) = rig.joints.get_mut(1) {
            let rest = joint.rotation;
            joint.set_key(0);
            joint.keys[0].easing = KeyEasing::EaseOut;
            joint.rotation = [0., 20., 18.];
            joint.set_key(28);
            joint.rotation = rest;
            joint.set_key(60);
        }
        scene.rig = Some(rig);
        let mut camera = Camera::default();
        camera.focus = Vec3::new(0., 1.2, -0.55);
        camera.yaw = 0.68;
        camera.radius = 11.;
        scene.shot_camera = Some(camera.saved());
        set_camera_key(&mut scene.camera_keys, 0, camera.saved());
        scene.camera_keys[0].easing = KeyEasing::EaseInOut;
        camera.yaw = -0.31;
        camera.radius = 8.8;
        set_camera_key(&mut scene.camera_keys, 60, camera.saved());
        scene
    }

    pub fn basic_template() -> Self {
        use glam::{vec3, Vec2};
        let mut scene = Self::example();
        scene.name = "Basic Outdoor".into();
        scene.objects.clear();
        let land = crate::landscape::Landscape::basin();
        let mut marker = Object::new(
            Shape::Box,
            0,
            vec3(0., land.height(Vec2::ZERO).unwrap() + 0.32, 0.),
        );
        marker.name = "Player Start Marker".into();
        marker.size = [0.9, 0.64, 0.9];
        marker.dynamic = false;
        marker.color = [210, 151, 75];
        scene.objects.push(marker);
        scene.landscape = Some(land);
        scene.lighting.tone_mapping = crate::stage::ToneMap::Aces;
        scene.lighting.exposure_ev = 0.3;
        scene.lighting.sky_brightness = 0.86;
        scene.lighting.sun_azimuth = -45.;
        scene.lighting.sun_elevation = 28.;
        scene.lighting.sun_strength = 1.22;
        scene.lighting.use_sun_temperature = true;
        scene.lighting.sun_temperature_k = 5550.;
        scene.lighting.sun_disk = true;
        scene.lighting.sun_source_angle_deg = 0.75;
        scene.lighting.fog_density = 0.0028;
        scene.lighting.cloud_cover = 0.57;
        scene
    }

    pub fn landscape_lab() -> Self {
        Self::parse(include_str!("../scenes/landscape-lab.json"))
            .expect("embedded Landscape Lab must be valid")
    }

    pub fn motion_lab() -> Self {
        Self::parse(include_str!("../scenes/motion-lab.json"))
            .expect("embedded Motion Lab must be valid")
    }

    pub fn parse(data: &str) -> Result<Self, String> {
        let scene: Scene = serde_json::from_str(data).map_err(|e| e.to_string())?;
        scene.validate()?;
        Ok(scene)
    }

    pub fn next_fracture_group(&self) -> u32 {
        (1..=self.objects.len() as u32 + 1)
            .find(|group| !self.objects.iter().any(|o| o.fracture_bond.is_some_and(|bond| bond.group == *group)))
            .expect("at least one free id in a set larger than the scene")
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err("Expected scene version 1".into());
        }
        if self.objects.len() > LIMIT {
            return Err(format!("Limit is {LIMIT} objects"));
        }
        let valid_name = |s: &str| {
            !s.trim().is_empty() && s.chars().count() <= 64 && !s.chars().any(char::is_control)
        };
        if !valid_name(&self.name) {
            return Err("Scene name must be 1–64 characters".into());
        }
        if !(-50. ..=50.).contains(&self.world_gravity()) {
            return Err("World gravity must be between -50 and 50 m/s^2".into());
        }
        if self.landscape.as_ref().is_some_and(|land| !land.valid()) {
            return Err("Invalid landscape heightfield or foliage cells".into());
        }
        if !crate::camera_track::valid_camera_keys(&self.camera_keys) {
            return Err(
                "Invalid shot camera keys: expected valid poses and increasing frames".into(),
            );
        }
        if self.rig.as_ref().is_some_and(|rig| !rig.valid()) {
            return Err("Invalid FK rig hierarchy or joint keys".into());
        }
        if self.bookmarks.len() > 9
            || self.bookmarks.iter().any(|bookmark| !bookmark.valid())
            || self.bookmarks.windows(2).any(|w| w[0].slot >= w[1].slot)
        {
            return Err(
                "Viewport bookmarks must have valid, unique slots in ascending order".into(),
            );
        }
        self.blueprints.validate(&self.objects)?;
        if !self.lighting.valid() || self.shot_camera.is_some_and(|c| !c.valid()) {
            return Err("Invalid lighting or shot camera settings".into());
        }
        let mut bond_groups = std::collections::BTreeMap::new();
        for (index, obj) in self.objects.iter().enumerate() {
            if !valid_name(&obj.name) {
                return Err(format!("Enter a name for object {}", index + 1));
            }
            if let Some(graph) = &obj.material {
                graph.surface(obj.color).map_err(|e| format!("{}: {e}", obj.name))?;
            }
            if obj.volume.is_some_and(|volume|
                !volume.valid() || obj.shape != Shape::Box || obj.dynamic
                || obj.animate_in_physics || obj.contact_signal || !obj.keys.is_empty()
                || obj.material.is_some() || obj.blueprint.is_some()) {
                return Err(format!("Invalid box volume or settings for {}", obj.name));
            }
            if obj.fracture_mesh.as_ref().is_some_and(|mesh| obj.shape != Shape::Box || obj.volume.is_some() || !mesh.valid()) {
                return Err(format!("Invalid closed convex fracture mesh for {}", obj.name));
            }
            if let Some(bond) = obj.fracture_bond {
                if !bond.valid() || obj.fracture_mesh.is_none() || !obj.dynamic || obj.animate_in_physics
                    || bond_groups.insert(bond.group, bond.break_impulse)
                        .is_some_and(|last| last != bond.break_impulse)
                {
                    return Err(format!("Invalid fracture bond or inconsistent group threshold for {}", obj.name));
                }
            }
            let sphere = obj.shape == Shape::Sphere;
            if !obj.valid_driven_track() {
                return Err(format!("{}: Animate in Physics needs a non-dynamic body and the same size at every key", obj.name));
            }
            if !stage::transform_valid(obj.position, obj.rotation, obj.size, sphere)
                || !(0.0..=1.0).contains(&obj.restitution)
                || !(0.0..=1.0).contains(&obj.friction)
                || obj.keys.iter().any(|k| {
                    k.frame > MAX_FRAME
                        || !stage::transform_valid(k.position, k.rotation, k.size, sphere)
                })
                || obj
                    .keys
                    .windows(2)
                    .any(|pair| pair[0].frame >= pair[1].frame)
            {
                return Err(format!(
                    "Invalid dimensions, transform or physics for {}",
                    obj.name
                ));
            }
        }
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > 1024 * 1024 {
            return Err("File exceeds 1 MiB".into());
        }
        Self::parse(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let data = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if data.len() > 1024 * 1024 {
            return Err("Scene exceeds the existing 1 MiB file format limit".into());
        }
        let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
            .map_err(|e| e.to_string())?;
        use std::io::Write;
        tmp.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
        tmp.as_file().sync_all().map_err(|e| e.to_string())?;
        tmp.persist(path).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let scene = Scene::example();
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("scene.json");
        scene.save(&path).unwrap();
        scene.save(&path).unwrap();
        assert_eq!(Scene::load(&path).unwrap(), scene);
    }
    #[test]
    fn optional_stage_settings_round_trip_and_invalid_keys_are_rejected() {
        let mut scene = Scene::example();
        assert!(scene.lighting.is_default());
        assert!(scene.shot_camera.is_none());
        assert!(!serde_json::to_string(&scene)
            .unwrap()
            .contains("\"lighting\""));
        scene.shot_camera = Some(crate::camera::Camera::default().saved());
        scene.lighting.exposure_ev = 1.5;
        scene.lighting.tone_mapping = crate::stage::ToneMap::Aces;
        scene.objects[0].set_key(12);
        scene.objects[0].position[0] += 1.;
        scene.objects[0].set_key(12);
        scene.objects[0].set_key(24);
        assert_eq!(scene.objects[0].keys.len(), 2);
        let json = serde_json::to_string(&scene).unwrap();
        assert_eq!(Scene::parse(&json).unwrap(), scene);
        scene.objects[0].keys.swap(0, 1);
        assert!(scene.validate().is_err());
    }
    #[test]
    fn landscape_sculpt_and_foliage_round_trip() {
        use crate::landscape::Brush;
        let mut scene = Scene::landscape_lab();
        let land = scene.landscape.as_mut().unwrap();
        land.dab(Brush::Raise, glam::Vec2::ZERO, 5., 2., 0.);
        land.dab(Brush::PaintTrees, glam::Vec2::ZERO, 3., 1., 0.);
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("landscape.json");
        scene.save(&path).unwrap();
        assert_eq!(Scene::load(&path).unwrap(), scene);
        let heights = &mut scene.landscape.as_mut().unwrap().heights;
        heights.pop();
        assert!(scene.validate().is_err());
    }

    #[test]
    fn rejects_invalid_dimensions_and_versions() {
        let mut scene = Scene::example();
        scene.version = 2;
        assert!(scene.validate().is_err());
        scene.version = 1;
        scene.objects[0].size[0] = 0.;
        assert!(scene.validate().is_err());
        scene.objects[0].shape = Shape::Sphere;
        scene.objects[0].size = [1., 1., 1.2];
        assert!(scene.validate().is_err());
    }
    #[test]
    fn ray_distance_is_in_world_units() {
        for shape in [Shape::Box, Shape::Sphere] {
            let mut obj = Object::new(shape, 1, Vec3::ZERO);
            obj.size = [2.; 3];
            assert_eq!(obj.hit(Vec3::Z * 5., -Vec3::Z, None), Some(4.));
            assert_eq!(obj.hit(Vec3::Z * 5., Vec3::Z, None), None);
            assert_eq!(obj.hit(Vec3::Z * 5., Vec3::Y, None), None);
        }
    }
}

#[cfg(test)]
mod bookmark_tests {
    use super::*;
    use crate::camera::{Bookmark, Camera, Projection};

    #[test]
    fn level_round_trip_persists_bookmarks_but_rejects_duplicate_or_unsorted_slots() {
        let mut level = Scene::example();
        let camera = Camera {
            projection: Projection::Top,
            fov_deg: None,
            ..Camera::default()
        };
        assert!(level.bookmarks.is_empty());
        level.bookmarks = vec![Bookmark::new(1, camera), Bookmark::new(4, camera)];
        let encoded = serde_json::to_string(&level).unwrap();
        let reopened = Scene::parse(&encoded).unwrap();
        assert_eq!(reopened.bookmarks, level.bookmarks);
        assert_eq!(reopened.bookmarks[0].restore().projection, Projection::Top);
        level.bookmarks.push(Bookmark::new(4, camera));
        assert!(level.validate().is_err());
        level.bookmarks[2].slot = 2;
        assert!(level.validate().is_err());
    }
}

use crate::{
    camera::SavedCamera,
    stage::{self, Lighting, TransformKey, MAX_FRAME},
};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const EXAMPLE: &str = include_str!("../scenes/drop-yard.json");
pub const LIMIT: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Box,
    Sphere,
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
    pub dynamic: bool,
    pub friction: f32,
    pub restitution: f32,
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
            dynamic: true,
            friction: 0.55,
            restitution: 0.3,
            keys: Vec::new(),
        }
    }

    pub fn orientation(&self) -> Quat {
        stage::orientation(self.rotation)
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
        };
        match self.keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(i) => self.keys[i] = key,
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
        let (near, far) = match self.shape {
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
            Shape::Sphere => {
                let a = v.length_squared();
                let b = p.dot(v);
                let delta = b * b - a * (p.length_squared() - 0.25);
                if delta < 0. {
                    return None;
                }
                ((-b - delta.sqrt()) / a, (-b + delta.sqrt()) / a)
            }
        };
        (near <= far && far >= 0.).then_some(near.max(0.))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub version: u32,
    pub name: String,
    pub objects: Vec<Object>,
    #[serde(default, skip_serializing_if = "Lighting::is_default")]
    pub lighting: Lighting,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_camera: Option<SavedCamera>,
}

impl Scene {
    pub fn example() -> Self {
        Self::parse(EXAMPLE).expect("embedded example must be valid")
    }

    pub fn parse(data: &str) -> Result<Self, String> {
        let scene: Scene = serde_json::from_str(data).map_err(|e| e.to_string())?;
        scene.validate()?;
        Ok(scene)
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
        if !self.lighting.valid() || self.shot_camera.is_some_and(|c| !c.valid()) {
            return Err("Invalid lighting or shot camera settings".into());
        }
        for (index, obj) in self.objects.iter().enumerate() {
            if !valid_name(&obj.name) {
                return Err(format!("Enter a name for object {}", index + 1));
            }
            let sphere = obj.shape == Shape::Sphere;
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

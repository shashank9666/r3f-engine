use crate::{
    scene::{Object, Shape},
    stage::PostProcess,
};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Volume {
    Blocking,
    CameraBlocking,
    Physics {
        gravity_y: f32,
    },
    Trigger,
    #[serde(rename = "kill_z")]
    KillZ,
    PostProcess {
        settings: PostProcess,
    },
    CullDistance {
        distance_m: f32,
    },
}

impl Volume {
    pub fn label(self) -> &'static str {
        match self {
            Self::Blocking => "Blocking Volume",
            Self::CameraBlocking => "Camera Blocking Volume",
            Self::Physics { .. } => "Physics Volume",
            Self::Trigger => "Trigger Volume",
            Self::KillZ => "Kill Z Volume",
            Self::PostProcess { .. } => "Post Process Volume",
            Self::CullDistance { .. } => "Cull Distance Volume",
        }
    }

    pub fn valid(self) -> bool {
        match self {
            Self::Physics { gravity_y } => (-50. ..=50.).contains(&gravity_y),
            Self::PostProcess { settings } => settings.valid(),
            Self::CullDistance { distance_m } => (1. ..=750.).contains(&distance_m),
            _ => true,
        }
    }

    pub fn make(self, index: usize, position: Vec3) -> Object {
        let mut o = Object::new(Shape::Box, index, position);
        o.name = format!("{} {index:02}", self.label());
        o.size = if matches!(self, Self::Blocking | Self::CameraBlocking) {
            [4., 2., 1.]
        } else {
            [8., 6., 8.]
        };
        o.dynamic = false;
        o.volume = Some(self);
        o
    }
}

pub fn contains(object: &Object, point: Vec3) -> bool {
    let local = object.orientation().conjugate() * (point - Vec3::from(object.position));
    local.abs().cmple(Vec3::from(object.size) * 0.5).all()
}

/// Sweep a free perspective camera eye against oriented camera-only boxes.
pub fn clip_camera(objects: &[Object], from: Vec3, to: Vec3) -> Vec3 {
    const CAMERA_CLEARANCE: f32 = 0.10;
    let delta = to - from;
    let length = delta.length();
    if length < 1e-6 || !length.is_finite() {
        return to;
    }
    let mut available = 1.0_f32;
    for o in objects
        .iter()
        .filter(|o| o.volume == Some(Volume::CameraBlocking))
    {
        let inverse = o.orientation().conjugate();
        let p = inverse * (from - Vec3::from(o.position));
        let v = inverse * delta;
        let half = Vec3::from(o.size) * 0.5 + Vec3::splat(CAMERA_CLEARANCE);
        // An editor can start Play while already inside a blocker. Do not trap them.
        if p.abs().cmplt(half).all() {
            continue;
        }
        let mut near = 0.0_f32;
        let mut far = 1.0_f32;
        for axis in 0..3 {
            if v[axis].abs() < 1e-8 {
                if p[axis].abs() > half[axis] {
                    near = f32::INFINITY;
                    break;
                }
            } else {
                let a = (-half[axis] - p[axis]) / v[axis];
                let b = (half[axis] - p[axis]) / v[axis];
                near = near.max(a.min(b));
                far = far.min(a.max(b));
            }
        }
        if near <= far && far > 0. {
            available = available.min((near - 0.001 / length).max(0.0));
        }
    }
    if available == 1. {
        to
    } else {
        from + delta * available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_sweep_stops_at_first_rotated_volume_and_allows_escape() {
        let mut wall = Volume::CameraBlocking.make(1, Vec3::ZERO);
        wall.rotation[1] = 90.;
        let mut farther = wall.clone();
        farther.position[0] = 3.;
        let from = Vec3::new(-5., 0., 1.);
        let to = Vec3::new(15., 0., 1.);
        let stopped = clip_camera(&[farther, wall.clone()], from, to);
        assert!((stopped.x - (-0.601)).abs() < 0.0001);
        assert_eq!(stopped.z, 1.);
        assert_eq!(clip_camera(&[wall.clone()], stopped, to), stopped);
        assert!(clip_camera(&[wall], Vec3::ZERO, to).abs_diff_eq(to, 1e-6));
    }

    #[test]
    fn rotated_volume_uses_local_extents_and_preserves_schema() {
        let mut o = Volume::Physics { gravity_y: 3. }.make(1, Vec3::new(10., 0., 0.));
        o.rotation[1] = 90.;
        o.size = [10., 2., 2.];
        assert!(contains(&o, Vec3::new(10., 0., 4.)));
        assert!(!contains(&o, Vec3::new(14., 0., 0.)));
        let data = serde_json::to_string(&o).unwrap();
        assert_eq!(o, serde_json::from_str(&data).unwrap());
    }
}

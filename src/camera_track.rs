use crate::{
    camera::SavedCamera,
    stage::{KeyEasing, MAX_FRAME},
};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraKey {
    pub frame: u32,
    pub camera: SavedCamera,
    #[serde(default, skip_serializing_if = "KeyEasing::is_linear")]
    pub easing: KeyEasing,
}

/// Insert a new key as Linear. Updating the camera at an existing key leaves its outgoing curve intact.
pub fn set_camera_key(keys: &mut Vec<CameraKey>, frame: u32, camera: SavedCamera) {
    match keys.binary_search_by_key(&frame, |key| key.frame) {
        Ok(i) => keys[i].camera = camera,
        Err(i) => keys.insert(
            i,
            CameraKey {
                frame,
                camera,
                easing: KeyEasing::Linear,
            },
        ),
    }
}

pub fn valid_camera_keys(keys: &[CameraKey]) -> bool {
    keys.iter()
        .all(|k| k.frame <= MAX_FRAME && k.camera.valid())
        && keys.windows(2).all(|w| w[0].frame < w[1].frame)
}

fn wrap_yaw(yaw: f32) -> f32 {
    if (-PI..=PI).contains(&yaw) {
        yaw
    } else {
        (yaw + PI).rem_euclid(TAU) - PI
    }
}

/// Sample a validated sorted camera track, clamping before/after its keys.
/// Between keys, the camera target, pitch and radius follow the outgoing curve;
/// yaw follows the shorter arc through the -pi/+pi seam.
pub fn sample_camera(keys: &[CameraKey], frame: f32) -> Option<SavedCamera> {
    if frame.is_nan() {
        return None;
    }
    let first = keys.first()?;
    let last = keys.last()?;
    if frame <= first.frame as f32 {
        return Some(first.camera);
    }
    if frame >= last.frame as f32 {
        return Some(last.camera);
    }
    let next = keys.partition_point(|key| (key.frame as f32) < frame);
    let (a, b) = (keys[next - 1], keys[next]);
    if frame == b.frame as f32 {
        return Some(b.camera);
    }
    let factor = a
        .easing
        .factor((frame - a.frame as f32) / (b.frame - a.frame) as f32);
    if factor == 0. {
        return Some(a.camera);
    }
    if factor == 1. {
        return Some(b.camera);
    }
    let (a, b) = (a.camera, b.camera);
    let lerp = |a, b| a + (b - a) * factor;
    Some(SavedCamera {
        focus: std::array::from_fn(|i| lerp(a.focus[i], b.focus[i])),
        pitch: lerp(a.pitch, b.pitch),
        radius: lerp(a.radius, b.radius),
        yaw: wrap_yaw(a.yaw + wrap_yaw(b.yaw - a.yaw) * factor),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;

    fn pose(yaw: f32, x: f32) -> SavedCamera {
        SavedCamera {
            focus: [x, 0., -x],
            yaw: yaw.to_radians(),
            pitch: x / 10.,
            radius: 2. + x,
        }
    }

    #[test]
    fn interpolates_short_arc_and_keeps_exact_endpoints() {
        let a = pose(170., 0.);
        let b = pose(-170., 8.);
        let mut keys = Vec::new();
        set_camera_key(&mut keys, 24, b);
        set_camera_key(&mut keys, 0, a);
        assert!(valid_camera_keys(&keys));
        assert_eq!(sample_camera(&keys, -5.), Some(a));
        assert_eq!(sample_camera(&keys, 0.), Some(a));
        assert_eq!(sample_camera(&keys, 24.), Some(b));
        assert_eq!(sample_camera(&keys, 96.), Some(b));
        assert_eq!(sample_camera(&keys, f32::NAN), None);
        assert_eq!(sample_camera(&[], 12.), None);
        let mid = sample_camera(&keys, 12.).unwrap();
        assert!(mid.valid());
        assert!((mid.yaw.abs() - PI).abs() < 1e-6);
        assert_eq!(mid.focus, [4., 0., -4.]);
        assert_eq!(mid.pitch, 0.4);
        assert_eq!(mid.radius, 6.);
        assert!(Camera::from(mid).eye().z < -8.);
    }

    #[test]
    fn outgoing_curves_overwrite_and_persist() {
        let mut keys = Vec::new();
        set_camera_key(&mut keys, 0, pose(0., 0.));
        set_camera_key(&mut keys, 40, pose(0., 4.));
        set_camera_key(&mut keys, 80, pose(0., 8.));
        keys[0].easing = KeyEasing::Hold;
        keys[1].easing = KeyEasing::EaseIn;
        set_camera_key(&mut keys, 0, pose(0., 1.));
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].easing, KeyEasing::Hold);
        assert_eq!(sample_camera(&keys, 39.99), Some(keys[0].camera));
        assert_eq!(sample_camera(&keys, 40.), Some(keys[1].camera));
        assert_eq!(sample_camera(&keys, 60.).unwrap().focus[0], 5.);
        let json = serde_json::to_string(&keys).unwrap();
        assert_eq!(serde_json::from_str::<Vec<CameraKey>>(&json).unwrap(), keys);
        let linear_key: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(linear_key[2].get("easing").is_none());
    }

    #[test]
    fn validation_rejects_invalid_pose_and_duplicate_unsorted_keys() {
        let mut keys = Vec::new();
        set_camera_key(&mut keys, 0, pose(0., 0.));
        set_camera_key(&mut keys, MAX_FRAME, pose(0., 1.));
        assert!(valid_camera_keys(&keys));
        keys.swap(0, 1);
        assert!(!valid_camera_keys(&keys));
        keys.swap(0, 1);
        keys[1].frame = 0;
        assert!(!valid_camera_keys(&keys));
        keys[1].frame = MAX_FRAME + 1;
        assert!(!valid_camera_keys(&keys));
        keys[1].frame = MAX_FRAME;
        keys[0].camera.radius = 0.;
        assert!(!valid_camera_keys(&keys));
    }
}

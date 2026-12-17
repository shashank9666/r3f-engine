use glam::{vec3, EulerRot, Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

pub const FPS: f32 = 24.;
pub const MAX_FRAME: u32 = 36_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(i32)]
pub enum ToneMap {
    #[default]
    None,
    Aces,
    Neutral,
}
impl ToneMap {
    pub const ALL: [Self; 3] = [Self::None, Self::Aces, Self::Neutral];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Aces => "ACES Filmic",
            Self::Neutral => "Neutral",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Lighting {
    pub tone_mapping: ToneMap,
    pub exposure_ev: f32,
    pub sky_brightness: f32,
    pub sun_azimuth: f32,
    pub sun_elevation: f32,
}

impl Default for Lighting {
    fn default() -> Self {
        let sun = vec3(-0.56, 0.86, 0.35).normalize();
        Self {
            tone_mapping: ToneMap::None,
            exposure_ev: 0.,
            sky_brightness: 1.,
            sun_azimuth: sun.x.atan2(sun.z).to_degrees(),
            sun_elevation: sun.y.asin().to_degrees(),
        }
    }
}

impl Lighting {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn valid(self) -> bool {
        (-6. ..=6.).contains(&self.exposure_ev)
            && (0. ..=4.).contains(&self.sky_brightness)
            && (-180. ..=180.).contains(&self.sun_azimuth)
            && (-90. ..=90.).contains(&self.sun_elevation)
    }

    pub fn sun(self) -> Vec3 {
        let (az_sin, az_cos) = self.sun_azimuth.to_radians().sin_cos();
        let (el_sin, el_cos) = self.sun_elevation.to_radians().sin_cos();
        vec3(az_sin * el_cos, el_sin, az_cos * el_cos)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransformKey {
    pub frame: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub size: [f32; 3],
}

pub fn orientation(rotation: [f32; 3]) -> Quat {
    let [x, y, z] = rotation.map(f32::to_radians);
    Quat::from_euler(EulerRot::XYZ, x, y, z)
}

pub fn transform_valid(
    position: [f32; 3],
    rotation: [f32; 3],
    size: [f32; 3],
    sphere: bool,
) -> bool {
    position.iter().all(|v| (-1000.0..=1000.0).contains(v))
        && rotation.iter().all(|v| (-360.0..=360.0).contains(v))
        && size.iter().all(|v| (0.05..=100.0).contains(v))
        && (!sphere || size == [size[0]; 3])
}

impl TransformKey {
    fn model(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.size.into(),
            orientation(self.rotation),
            self.position.into(),
        )
    }
}

pub fn sample_transform(keys: &[TransformKey], frame: f32) -> Option<Mat4> {
    let first = keys.first()?;
    let last = keys.last()?;
    if frame <= first.frame as f32 || keys.len() == 1 {
        return Some(first.model());
    }
    if frame >= last.frame as f32 {
        return Some(last.model());
    }
    let next = keys
        .partition_point(|key| (key.frame as f32) < frame)
        .clamp(1, keys.len() - 1);
    let (a, b) = (keys[next - 1], keys[next]);
    let t = ((frame - a.frame as f32) / (b.frame - a.frame) as f32).clamp(0., 1.);
    Some(Mat4::from_scale_rotation_translation(
        Vec3::from(a.size).lerp(b.size.into(), t),
        orientation(a.rotation).slerp(orientation(b.rotation), t),
        Vec3::from(a.position).lerp(b.position.into(), t),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sun_defaults_and_vertical_angles_are_valid() {
        let original = vec3(-0.56, 0.86, 0.35).normalize();
        assert!(Lighting::default().sun().abs_diff_eq(original, 1e-6));
        let mut light = Lighting {
            sun_azimuth: 90.,
            sun_elevation: 0.,
            ..Default::default()
        };
        assert!(light.sun().abs_diff_eq(Vec3::X, 1e-6));
        light.sun_elevation = 90.;
        assert!(light.sun().abs_diff_eq(Vec3::Y, 1e-6));
        light.exposure_ev = f32::NAN;
        assert!(!light.valid());
    }

    #[test]
    fn single_key_applies_all_channels_and_multiple_keys_interpolate() {
        let a = TransformKey {
            frame: 12,
            position: [1., 2., 3.],
            rotation: [0., 45., 0.],
            size: [2., 2., 2.],
        };
        for frame in [0., 12., 100.] {
            assert_eq!(sample_transform(&[a], frame), Some(a.model()));
        }
        let b = TransformKey {
            frame: 36,
            position: [3., 2., 1.],
            rotation: [0., 135., 0.],
            size: [4., 4., 4.],
        };
        let (scale, rot, pos) = sample_transform(&[a, b], 24.)
            .unwrap()
            .to_scale_rotation_translation();
        assert!(scale.abs_diff_eq(Vec3::splat(3.), 1e-5));
        assert!(pos.abs_diff_eq(vec3(2., 2., 2.), 1e-5));
        assert!((rot * Vec3::Z).abs_diff_eq(Vec3::X, 1e-5));
        assert!(sample_transform(&[], 24.).is_none());
    }
}

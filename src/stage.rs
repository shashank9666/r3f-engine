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

/// Display grading shared by the sky and geometry; neutral values preserve old levels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PostProcess {
    pub enabled: bool,
    pub saturation: f32,
    pub contrast: f32,
    pub brightness: f32,
    pub hue_shift_deg: f32,
    pub vignette_intensity: f32,
    pub vignette_radius: f32,
    pub vignette_softness: f32,
    pub motion_blur: f32,
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub dof_strength: f32,
    pub focus_distance: f32,
    pub focus_range: f32,
    pub ambient_occlusion: f32,
    pub film_grain: f32,
    pub chromatic_aberration: f32,
    pub sharpen: f32,
    pub lens_distortion: f32,
    pub fxaa: bool,
    pub grayscale: f32,
    pub sepia: f32,
    pub gamma: f32,
    pub color_depth: u8,
    pub pixelation: f32,
    pub scanlines: f32,
    pub dot_screen: f32,
    pub tilt_shift: f32,
    pub depth_debug: f32,
    pub depth_outline: f32,
}

impl Default for PostProcess {
    fn default() -> Self {
        Self {
            enabled: true,
            saturation: 1.,
            contrast: 1.,
            brightness: 0.,
            hue_shift_deg: 0.,
            vignette_intensity: 0.,
            vignette_radius: 0.55,
            vignette_softness: 0.45,
            motion_blur: 0.,
            bloom_intensity: 0.,
            bloom_threshold: 1.,
            dof_strength: 0.,
            focus_distance: 20.,
            focus_range: 4.,
            ambient_occlusion: 0.,
            film_grain: 0.,
            chromatic_aberration: 0.,
            sharpen: 0.,
            lens_distortion: 0.,
            fxaa: false,
            grayscale: 0.,
            sepia: 0.,
            gamma: 1.,
            color_depth: 8,
            pixelation: 0.,
            scanlines: 0.,
            dot_screen: 0.,
            tilt_shift: 0.,
            depth_debug: 0.,
            depth_outline: 0.,
        }
    }
}

impl PostProcess {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn valid(self) -> bool {
        (0. ..=2.).contains(&self.saturation)
            && (0. ..=2.).contains(&self.contrast)
            && (-1. ..=1.).contains(&self.brightness)
            && (-180. ..=180.).contains(&self.hue_shift_deg)
            && (0. ..=1.).contains(&self.vignette_intensity)
            && (0. ..=1.).contains(&self.vignette_radius)
            && (0.01..=1.).contains(&self.vignette_softness)
            && (0. ..=1.).contains(&self.motion_blur)
            && (0. ..=2.).contains(&self.bloom_intensity)
            && (0. ..=4.).contains(&self.bloom_threshold)
            && (0. ..=1.).contains(&self.dof_strength)
            && (0.1..=500.).contains(&self.focus_distance)
            && (0.1..=60.).contains(&self.focus_range)
            && (0. ..=1.).contains(&self.ambient_occlusion)
            && (0. ..=1.).contains(&self.film_grain)
            && (0. ..=1.).contains(&self.chromatic_aberration)
            && (0. ..=1.).contains(&self.sharpen)
            && (-1. ..=1.).contains(&self.lens_distortion)
            && (0. ..=1.).contains(&self.grayscale)
            && (0. ..=1.).contains(&self.sepia)
            && (0.25..=4.).contains(&self.gamma)
            && (2..=8).contains(&self.color_depth)
            && (0. ..=32.).contains(&self.pixelation)
            && (0. ..=1.).contains(&self.scanlines)
            && (0. ..=1.).contains(&self.dot_screen)
            && (0. ..=1.).contains(&self.tilt_shift)
            && (0. ..=1.).contains(&self.depth_debug)
            && (0. ..=1.).contains(&self.depth_outline)
    }

    /// Skip offscreen allocation for a neutral grade or focus parameters alone.
    pub fn needs_framebuffer(self, perspective: bool) -> bool {
        self.enabled
            && (self.bloom_intensity > 0.
                || (perspective && (self.dof_strength > 0. || self.ambient_occlusion > 0.))
                || self.film_grain > 0.
                || self.chromatic_aberration > 0.
                || self.sharpen > 0.
                || self.lens_distortion != 0.
                || self.pixelation > 1.
                || self.scanlines > 0.
                || self.dot_screen > 0.
                || self.tilt_shift > 0.
                || (perspective && (self.depth_debug > 0. || self.depth_outline > 0.))
                || self.fxaa)
    }

    pub fn active(self) -> bool {
        self.enabled
            && (self.saturation != 1.
                || self.contrast != 1.
                || self.brightness != 0.
                || self.hue_shift_deg != 0.
                || self.vignette_intensity != 0.
                || self.grayscale != 0.
                || self.sepia != 0.
                || self.gamma != 1.
                || self.color_depth != 8)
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
    pub sun_strength: f32,
    pub use_sun_temperature: bool,
    pub sun_temperature_k: f32,
    pub sun_disk: bool,
    pub sun_source_angle_deg: f32,
    pub fog_density: f32,
    pub cloud_cover: f32,
    pub cloud_base_m: f32,
    #[serde(skip_serializing_if = "crate::weather::Weather::is_default")]
    pub(crate) weather: crate::weather::Weather,
    #[serde(skip_serializing_if = "PostProcess::is_default")]
    pub post: PostProcess,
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
            sun_strength: 1.,
            use_sun_temperature: false,
            sun_temperature_k: 6500.,
            sun_disk: false,
            sun_source_angle_deg: 0.5357,
            fog_density: 0.,
            cloud_cover: 0.,
            cloud_base_m: 140.,
            weather: Default::default(),
            post: PostProcess::default(),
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
            && (0. ..=8.).contains(&self.sun_strength)
            && (1700. ..=12000.).contains(&self.sun_temperature_k)
            && (0.1..=5.).contains(&self.sun_source_angle_deg)
            && (0. ..=0.08).contains(&self.fog_density)
            && (0. ..=1.).contains(&self.cloud_cover)
            && (45. ..=650.).contains(&self.cloud_base_m)
            && self.weather.valid()
            && self.post.valid()
    }

    // Linear tint interpolated around daylight white. Not a spectral sky model.
    pub fn sun_tint(self) -> Vec3 {
        if !self.use_sun_temperature {
            return vec3(1.07, 0.93, 0.73);
        }
        if self.sun_temperature_k <= 6500. {
            vec3(1., 0.30, 0.085).lerp(Vec3::ONE, ((self.sun_temperature_k - 1700.) / 4800.).sqrt())
        } else {
            Vec3::ONE.lerp(
                vec3(0.66, 0.79, 1.),
                (self.sun_temperature_k - 6500.) / 5500.,
            )
        }
    }

    pub fn aim_sun(&mut self, dx_degrees: f32, dy_degrees: f32) {
        if !dx_degrees.is_finite() || !dy_degrees.is_finite()
            || (dx_degrees == 0. && dy_degrees == 0.)
        {
            return;
        }
        self.sun_azimuth = (self.sun_azimuth + dx_degrees + 180.).rem_euclid(360.) - 180.;
        self.sun_elevation = (self.sun_elevation + dy_degrees).clamp(-90., 90.);
    }

    pub fn sun(self) -> Vec3 {
        let (az_sin, az_cos) = self.sun_azimuth.to_radians().sin_cos();
        let (el_sin, el_cos) = self.sun_elevation.to_radians().sin_cos();
        vec3(az_sin * el_cos, el_sin, az_cos * el_cos)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyEasing {
    #[default]
    Linear,
    Smooth,
    Hold,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl KeyEasing {
    pub const ALL: [Self; 6] = [
        Self::Linear,
        Self::Smooth,
        Self::Hold,
        Self::EaseIn,
        Self::EaseOut,
        Self::EaseInOut,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Smooth => "Smooth",
            Self::Hold => "Hold",
            Self::EaseIn => "Ease In",
            Self::EaseOut => "Ease Out",
            Self::EaseInOut => "Ease In/Out",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Linear => "Constant interpolation speed.",
            Self::Smooth => "Ease in and out with zero endpoint speed.",
            Self::Hold => {
                "Hold this pose until the next key, then jump. For physics, prefer Smooth."
            }
            Self::EaseIn => "Start slowly and accelerate into the next key.",
            Self::EaseOut => "Start fast and slow down into the next key.",
            Self::EaseInOut => "A stronger ease at both endpoints.",
        }
    }

    pub fn is_linear(&self) -> bool {
        *self == Self::Linear
    }

    /// The outgoing interpolation factor, with exact endpoints and a clamped input.
    pub fn factor(self, t: f32) -> f32 {
        let t = if t.is_nan() { 0. } else { t.clamp(0., 1.) };
        if t == 0. || t == 1. {
            return t;
        }
        match self {
            Self::Linear => t,
            Self::Smooth => t * t * (3. - 2. * t),
            Self::Hold => 0.,
            Self::EaseIn => t * t,
            Self::EaseOut => t * (2. - t),
            Self::EaseInOut => {
                if t < 0.5 {
                    4. * t * t * t
                } else {
                    let remaining = 1. - t;
                    1. - 4. * remaining * remaining * remaining
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransformKey {
    pub frame: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub size: [f32; 3],
    #[serde(default, skip_serializing_if = "KeyEasing::is_linear")]
    pub easing: KeyEasing,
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
    let t = a
        .easing
        .factor(((frame - a.frame as f32) / (b.frame - a.frame) as f32).clamp(0., 1.));
    if t == 0. {
        return Some(a.model());
    }
    if t == 1. {
        return Some(b.model());
    }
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
    fn easing_is_outgoing_and_hold_reaches_exact_interior_key() {
        let linear: TransformKey = serde_json::from_str(
            r#"{"frame":0,"position":[0,0,0],"rotation":[0,0,0],"size":[1,1,1]}"#,
        )
        .unwrap();
        assert_eq!(linear.easing, KeyEasing::Linear);
        assert!(!serde_json::to_string(&linear).unwrap().contains("easing"));
        let end = TransformKey {
            frame: 20,
            position: [20., 0., 0.],
            ..linear
        };
        let third = TransformKey {
            frame: 40,
            position: [40., 0., 0.],
            ..linear
        };
        let smooth = TransformKey {
            easing: KeyEasing::Smooth,
            ..linear
        };
        assert_eq!(sample_transform(&[linear, end], 5.).unwrap().w_axis.x, 5.);
        assert_eq!(
            sample_transform(&[smooth, end], 5.).unwrap().w_axis.x,
            3.125
        );
        let hold = TransformKey {
            easing: KeyEasing::Hold,
            ..linear
        };
        let persisted = serde_json::to_string(&hold).unwrap();
        assert_eq!(
            serde_json::from_str::<TransformKey>(&persisted).unwrap(),
            hold
        );
        assert_eq!(
            sample_transform(&[hold, end, third], 19.9).unwrap(),
            hold.model()
        );
        assert_eq!(
            sample_transform(&[hold, end, third], 20.).unwrap(),
            end.model()
        );
        assert_eq!(
            sample_transform(&[hold, end, third], 25.).unwrap().w_axis.x,
            25.
        );
    }

    #[test]
    fn new_easing_curves_are_bounded_and_keep_exact_endpoints() {
        for ease in KeyEasing::ALL {
            assert_eq!(ease.factor(-1.), 0.);
            assert_eq!(ease.factor(1.), 1.);
            assert_eq!(ease.factor(2.), 1.);
            assert_eq!(ease.factor(f32::NAN), 0.);
            let mut last = 0.;
            for n in 1..=100 {
                let factor = ease.factor(n as f32 / 100.);
                assert!(factor >= last && factor <= 1.);
                last = factor;
            }
        }
        assert_eq!(KeyEasing::EaseIn.factor(0.25), 0.0625);
        assert_eq!(KeyEasing::EaseOut.factor(0.25), 0.4375);
        assert_eq!(KeyEasing::EaseInOut.factor(0.25), 0.0625);
        assert_eq!(KeyEasing::EaseInOut.factor(0.75), 0.9375);
        assert_eq!(
            serde_json::to_string(&KeyEasing::EaseInOut).unwrap(),
            r#""ease_in_out""#
        );
    }

    #[test]
    fn single_key_applies_all_channels_and_multiple_keys_interpolate() {
        let a = TransformKey {
            frame: 12,
            position: [1., 2., 3.],
            rotation: [0., 45., 0.],
            size: [2., 2., 2.],
            easing: KeyEasing::Linear,
        };
        for frame in [0., 12., 100.] {
            assert_eq!(sample_transform(&[a], frame), Some(a.model()));
        }
        let b = TransformKey {
            frame: 36,
            position: [3., 2., 1.],
            rotation: [0., 135., 0.],
            size: [4., 4., 4.],
            easing: KeyEasing::Linear,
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

#[cfg(test)]
mod post_process_tests {
    use super::*;

    #[test]
    fn legacy_lighting_stays_neutral_and_omits_default_post_effects() {
        let lighting: Lighting = serde_json::from_str(r#"{"exposure_ev":1.25}"#).unwrap();
        assert!(!lighting.post.active());
        assert!(serde_json::to_value(lighting)
            .unwrap()
            .get("post")
            .is_none());
    }

    #[test]
    fn advanced_controls_are_neutral_by_default_and_validate_saved_ranges() {
        let mut post = PostProcess::default();
        assert!(!post.needs_framebuffer(true));
        post.focus_distance = 6.;
        assert!(!post.needs_framebuffer(true));
        post.dof_strength = 0.5;
        assert!(post.needs_framebuffer(true));
        assert!(!post.needs_framebuffer(false));
        post.bloom_intensity = 0.8;
        assert!(post.needs_framebuffer(false));
        post.enabled = false;
        assert!(!post.needs_framebuffer(true));
        assert_eq!(
            serde_json::from_str::<PostProcess>(&serde_json::to_string(&post).unwrap()).unwrap(),
            post
        );
        post.lens_distortion = f32::INFINITY;
        assert!(!post.valid());
    }

    #[test]
    fn catalog_fields_respect_limits_and_only_allocate_when_required() {
        let legacy: PostProcess = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy, PostProcess::default());
        assert_eq!(legacy.color_depth, 8);

        let grading = PostProcess {
            grayscale: 0.75,
            sepia: 0.4,
            gamma: 1.5,
            color_depth: 3,
            ..legacy
        };
        assert!(grading.valid() && grading.active());
        assert!(!grading.needs_framebuffer(true));

        let lens = PostProcess {
            pixelation: 12.,
            scanlines: 0.6,
            dot_screen: 0.5,
            tilt_shift: 0.7,
            ..legacy
        };
        assert!(lens.valid() && lens.needs_framebuffer(false));

        let diagnostic = PostProcess {
            depth_debug: 1.,
            depth_outline: 0.7,
            ..legacy
        };
        assert!(diagnostic.valid() && diagnostic.needs_framebuffer(true));
        assert!(!diagnostic.needs_framebuffer(false));
        assert!(!PostProcess {
            enabled: false,
            ..lens
        }
        .needs_framebuffer(true));
        assert!(!PostProcess {
            enabled: false,
            ..grading
        }
        .active());

        let serialized = serde_json::to_string(&diagnostic).unwrap();
        assert_eq!(
            serde_json::from_str::<PostProcess>(&serialized).unwrap(),
            diagnostic
        );
        assert!(!PostProcess {
            gamma: 0.,
            ..legacy
        }
        .valid());
        assert!(!PostProcess {
            color_depth: 1,
            ..legacy
        }
        .valid());
        assert!(!PostProcess {
            pixelation: 33.,
            ..legacy
        }
        .valid());
        assert!(!PostProcess {
            grayscale: f32::NAN,
            ..legacy
        }
        .valid());
    }

    #[test]
    fn authored_settings_round_trip_and_bypass_preserves_values() {
        let mut lighting: Lighting = serde_json::from_str(
            r#"{"post":{"saturation":0.4,"vignette_intensity":0.65,"vignette_radius":0.2}}"#,
        )
        .unwrap();
        assert!(lighting.valid() && lighting.post.active());
        let saved = serde_json::to_string(&lighting).unwrap();
        assert_eq!(serde_json::from_str::<Lighting>(&saved).unwrap(), lighting);
        lighting.post.enabled = false;
        assert!(!lighting.post.active());
        assert_eq!(lighting.post.vignette_intensity, 0.65);
        lighting.post.vignette_softness = 0.;
        assert!(!lighting.valid());
    }
}

#[test]
fn directional_light_aim_wraps_clamps_and_reopens() {
    let mut light = Lighting { sun_azimuth: 179., sun_elevation: 14., sun_disk: true, ..Lighting::default() };
    let before = light.sun();
    light.aim_sun(7., 85.);
    assert_eq!((light.sun_azimuth, light.sun_elevation), (-174., 90.));
    assert!((before - light.sun()).length() > 0.5);
    assert!(light.valid());
    let round_trip: Lighting = serde_json::from_str(&serde_json::to_string(&light).unwrap()).unwrap();
    assert_eq!(light, round_trip);
    assert_eq!(light.sun(), round_trip.sun());
    light.aim_sun(f32::NAN, 10.);
    assert_eq!(light, round_trip);
}

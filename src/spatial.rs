use crate::{
    scene::Object,
    stage::PostProcess,
    volumes::{contains, Volume},
};
use glam::Vec3;

/// Newer post-process volumes win if they overlap; active culling volumes use the
/// shortest limit. These are presentation-only and never mutate the scene or physics.
pub fn settings_at(objects: &[Object], eye: Vec3, base: PostProcess) -> (PostProcess, Option<f32>) {
    let mut post = base;
    let mut distance: Option<f32> = None;
    for object in objects {
        let Some(kind) = object.volume.as_ref() else {
            continue;
        };
        if !contains(object, eye) {
            continue;
        }
        match kind {
            Volume::PostProcess { settings } if settings.enabled => post = *settings,
            Volume::CullDistance { distance_m } => {
                distance = Some(distance.map_or(*distance_m, |old| old.min(*distance_m)))
            }
            _ => {}
        }
    }
    (post, distance)
}

/// Conservative sphere bound so a large actor crossing the distance limit cannot
/// disappear while part of its geometry is still in range.
pub fn in_range(eye: Vec3, model: glam::Mat4, distance: Option<f32>) -> bool {
    distance.is_none_or(|limit| {
        let p = model.w_axis.truncate();
        let radius = Vec3::new(
            model.x_axis.truncate().length_squared(),
            model.y_axis.truncate().length_squared(),
            model.z_axis.truncate().length_squared(),
        )
        .element_sum()
        .sqrt()
            * 0.5;
        p.distance_squared(eye) <= (limit + radius).powi(2)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Shape;

    #[test]
    fn view_volumes_are_region_scoped_and_deterministic() {
        let mut region = Object::new(Shape::Box, 1, Vec3::ZERO);
        region.size = [10., 4., 2.];
        region.rotation[1] = 90.;
        region.dynamic = false;
        let mut grade = region.clone();
        let post = PostProcess {
            saturation: 0.4,
            ..Default::default()
        };
        grade.volume = Some(Volume::PostProcess { settings: post });
        region.volume = Some(Volume::CullDistance { distance_m: 20. });
        let mut second = region.clone();
        second.volume = Some(Volume::CullDistance { distance_m: 13. });
        let volumes = [grade, region, second];
        assert_eq!(
            settings_at(&volumes, Vec3::new(0., 0., 4.), Default::default()),
            (post, Some(13.))
        );
        assert_eq!(
            settings_at(&volumes, Vec3::new(4., 0., 0.), Default::default()),
            (PostProcess::default(), None)
        );
        let model = glam::Mat4::from_scale_rotation_translation(
            Vec3::splat(2.),
            glam::Quat::IDENTITY,
            Vec3::X * 14.,
        );
        assert!(in_range(Vec3::ZERO, model, Some(13.)));
        assert!(!in_range(Vec3::ZERO, model, Some(8.)));
    }
}

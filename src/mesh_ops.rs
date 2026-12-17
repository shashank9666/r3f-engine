use crate::{
    scene::{Object, Shape},
    stage::{orientation, transform_valid},
};
use glam::{EulerRot, Mat3, Quat, Vec3};

const MIN_SIZE: f32 = 0.05;
const WITHIN_WORLD: &str = "A piece would lie outside the editor's world bounds.";

fn valid_source(source: &Object) -> bool {
    transform_valid(
        source.position,
        source.rotation,
        source.size,
        source.shape == Shape::Sphere,
    )
}

fn require_box(source: &Object) -> Result<(), &'static str> {
    if source.shape != Shape::Box {
        return Err("This tool works on box primitives.");
    }
    if !valid_source(source) {
        return Err("The selected box has an invalid transform.");
    }
    Ok(())
}

// Scene v1 names allow 64 Unicode characters.
fn with_suffix(name: &str, suffix: &str) -> String {
    name.chars()
        .take(64_usize.saturating_sub(suffix.chars().count()))
        .chain(suffix.chars())
        .collect()
}

fn piece(
    source: &Object,
    suffix: &str,
    local_position: Vec3,
    size: Vec3,
    dynamic: bool,
) -> Result<Object, &'static str> {
    if size.min_element() < MIN_SIZE {
        return Err("A piece would be smaller than 0.05 m.");
    }
    let position = (Vec3::from(source.position) + source.orientation() * local_position).to_array();
    if !position
        .iter()
        .all(|coord| (-1000.0..=1000.0).contains(coord))
    {
        return Err(WITHIN_WORLD);
    }
    // The original track describes a single actor. It cannot drive any of the
    // replacement pieces without an explicit retargeting operation.
    Ok(Object {
        name: with_suffix(&source.name, suffix),
        position,
        size: size.to_array(),
        dynamic,
        animate_in_physics: false,
        contact_signal: false,
        keys: Vec::new(),
        ..source.clone()
    })
}

/// Partition a box at a fraction measured from its negative local-axis face.
pub fn split_box(source: &Object, axis: usize, fraction: f32) -> Result<[Object; 2], &'static str> {
    require_box(source)?;
    if axis >= 3 || !(0.0..1.0).contains(&fraction) || fraction == 0.0 {
        return Err("Choose X, Y, or Z and a cut strictly inside the box.");
    }
    let size = Vec3::from(source.size);
    let mut a = size;
    a[axis] *= fraction;
    let mut b = size;
    b[axis] -= a[axis];
    let mut offset_a = Vec3::ZERO;
    offset_a[axis] = -b[axis] / 2.0;
    let mut offset_b = Vec3::ZERO;
    offset_b[axis] = a[axis] / 2.0;
    Ok([
        piece(source, " - A", offset_a, a, source.dynamic)?,
        piece(source, " - B", offset_b, b, source.dynamic)?,
    ])
}

/// Reflect an actor and its keys over a world-origin plane. Reflecting its
/// rotation basis on both sides keeps a proper rotation and positive sizes:
/// box and sphere primitives are symmetric under the compensating local reflection.
pub fn mirror_duplicate(source: &Object, axis: usize) -> Result<Object, &'static str> {
    if axis >= 3 {
        return Err("Choose the X, Y, or Z mirror plane normal.");
    }
    if !valid_source(source) {
        return Err("The selected actor has an invalid transform.");
    }
    let mut flip = Vec3::ONE;
    flip[axis] = -1.0;
    let reflection = Mat3::from_diagonal(flip);
    let mirror_rotation = |rotation| {
        let basis = reflection * Mat3::from_quat(orientation(rotation)) * reflection;
        let (x, y, z) = Quat::from_mat3(&basis).to_euler(EulerRot::XYZ);
        [x.to_degrees(), y.to_degrees(), z.to_degrees()]
    };
    let mirror_position = |position: [f32; 3]| {
        let mut result = position;
        result[axis] = -result[axis];
        result
    };
    let mut copy = source.clone();
    copy.name = with_suffix(&source.name, " - Mirror");
    copy.position = mirror_position(copy.position);
    copy.rotation = mirror_rotation(copy.rotation);
    for key in &mut copy.keys {
        key.position = mirror_position(key.position);
        key.rotation = mirror_rotation(key.rotation);
    }
    Ok(copy)
}

/// Produce a repeatable set of dynamic box fragments in the source's local
/// space. Interior seams have a small positive clearance so the existing
/// physics solver can freely separate the fragments after a contact.
pub fn fracture_box(source: &Object, cells: [u8; 3]) -> Result<Vec<Object>, &'static str> {
    require_box(source)?;
    if cells.iter().any(|n| !(1..=4).contains(n)) || cells == [1, 1, 1] {
        return Err("Choose 1-4 pieces per axis, at least two in total.");
    }
    let ranges = (0..3)
        .map(|axis| {
            let dim = source.size[axis];
            let n = cells[axis];
            let cell_size = dim / f32::from(n);
            let clearance = (cell_size * 0.01).min(0.002);
            (0..n)
                .map(|i| {
                    let lo = -dim / 2.0 + cell_size * f32::from(i);
                    let hi = -dim / 2.0 + cell_size * f32::from(i + 1);
                    (
                        lo + if i == 0 { 0.0 } else { clearance },
                        hi - if i + 1 == n { 0.0 } else { clearance },
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut pieces = Vec::new();
    for &(z0, z1) in &ranges[2] {
        for &(y0, y1) in &ranges[1] {
            for &(x0, x1) in &ranges[0] {
                let lo = Vec3::new(x0, y0, z0);
                let hi = Vec3::new(x1, y1, z1);
                pieces.push(piece(
                    source,
                    &format!(" - Cell {:02}", pieces.len() + 1),
                    (lo + hi) * 0.5,
                    hi - lo,
                    true,
                )?);
            }
        }
    }
    Ok(pieces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;

    fn rotated_box() -> Object {
        let mut source = Object::new(Shape::Box, 1, Vec3::new(2.0, 1.0, -3.0));
        source.name = "界".repeat(64);
        source.rotation = [15.0, 35.0, 22.0];
        source.size = [2.0, 3.0, 4.0];
        source.dynamic = false;
        source
    }

    fn local_center(source: &Object, child: &Object) -> Vec3 {
        source.orientation().inverse() * (Vec3::from(child.position) - Vec3::from(source.position))
    }

    #[test]
    fn rotated_cut_preserves_local_orientation_and_joins_at_the_requested_plane() {
        let mut source = rotated_box();
        source.contact_signal = true;
        source.animate_in_physics = true;
        source.set_key(0);
        let [a, b] = split_box(&source, 2, 0.25).unwrap();
        assert_eq!(a.size, [2.0, 3.0, 1.0]);
        assert_eq!(b.size, [2.0, 3.0, 3.0]);
        assert_eq!(a.rotation, source.rotation);
        assert_eq!(b.rotation, source.rotation);
        assert!(local_center(&source, &a).abs_diff_eq(Vec3::NEG_Z * 1.5, 1e-5));
        assert!(local_center(&source, &b).abs_diff_eq(Vec3::Z * 0.5, 1e-5));
        for child in [&a, &b] {
            assert!(child.keys.is_empty());
            assert!(!child.dynamic && !child.animate_in_physics && !child.contact_signal);
            assert_eq!(child.name.chars().count(), 64);
            assert_eq!(child.color, source.color);
        }
        assert!(split_box(&source, 0, f32::NAN).is_err());
        assert!(split_box(&source, 1, 0.999).is_err());
        assert!(split_box(&source, 3, 0.5).is_err());
        let mut stage = Scene::example();
        stage.objects = vec![a, b];
        assert!(stage.validate().is_ok());
    }

    #[test]
    fn mirrored_box_and_keys_preserve_positive_sizes_and_reflect_the_geometry() {
        let mut source = rotated_box();
        source.set_key(12);
        source.position[1] += 2.;
        source.rotation[0] += 10.;
        source.set_key(24);
        source.animate_in_physics = true;
        source.contact_signal = true;
        let copy = mirror_duplicate(&source, 1).unwrap();
        assert_eq!(copy.size, source.size);
        assert_eq!(copy.keys.len(), source.keys.len());
        assert!(copy.animate_in_physics && copy.contact_signal);
        let local_point = Vec3::new(-0.5, 0.5, 0.5);
        let flip = |p: Vec3| p * Vec3::new(1., -1., 1.);
        for frame in [None, Some(12.), Some(15.), Some(24.)] {
            let point = source.model_at(frame).transform_point3(local_point);
            let mirrored = copy.model_at(frame).transform_point3(flip(local_point));
            assert!(mirrored.abs_diff_eq(flip(point), 1e-4));
        }
        let mut stage = Scene::example();
        stage.objects = vec![copy];
        assert!(stage.validate().is_ok());
    }

    #[test]
    fn fracture_is_repeatable_and_separates_collision_volumes() {
        let source = rotated_box();
        let pieces = fracture_box(&source, [3, 2, 2]).unwrap();
        assert_eq!(pieces.len(), 12);
        assert_eq!(pieces, fracture_box(&source, [3, 2, 2]).unwrap());
        for (i, a) in pieces.iter().enumerate() {
            assert!(a.dynamic);
            assert_eq!(a.rotation, source.rotation);
            let sa = Vec3::from(a.size) / 2.0;
            let ca = local_center(&source, a);
            assert!((ca.abs() + sa)
                .cmple(Vec3::from(source.size) * 0.5 + Vec3::splat(1e-5))
                .all());
            for b in &pieces[i + 1..] {
                let delta = (ca - local_center(&source, b)).abs();
                assert!(delta.cmpgt(sa + Vec3::from(b.size) * 0.5).any());
            }
        }
        assert!(fracture_box(&source, [1, 1, 1]).is_err());
        assert!(fracture_box(&source, [0, 2, 2]).is_err());
        assert!(fracture_box(&source, [2, 4, 5]).is_err());
        let mut stage = Scene::example();
        stage.objects = pieces;
        assert!(stage.validate().is_ok());
    }
}

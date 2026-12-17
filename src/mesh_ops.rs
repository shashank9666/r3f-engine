use crate::{
    scene::{Object, Shape},
    stage::{orientation, transform_valid},
};
use glam::{EulerRot, Mat3, Quat, Vec3};
use crate::fracture_mesh::Mesh;
use std::sync::Arc;

pub const OCTANT_ORIGIN: f32 = 0.1875; // Ball-octant volume centroid for radius 0.5.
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
    if source.shape != Shape::Box || source.volume.is_some() || source.fracture_mesh.is_some() {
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
        blueprint: None,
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
    let octant = source.shape.sphere_octant_sign().is_some();
    let local_reflection = if octant {
        Mat3::from_diagonal(Vec3::new(-1., 1., 1.))
    } else {
        reflection
    };
    let mirror_rotation = |rotation| {
        let basis = reflection * Mat3::from_quat(orientation(rotation)) * local_reflection;
        let (x, y, z) = Quat::from_mat3(&basis).to_euler(EulerRot::XYZ);
        [x.to_degrees(), y.to_degrees(), z.to_degrees()]
    };
    let mirror_position = |position: [f32; 3]| {
        let mut result = position;
        result[axis] = -result[axis];
        result
    };
    let mut copy = source.clone();
    copy.fracture_bond = None;
    copy.shape = match source.shape {
        Shape::SphereOctant => Shape::SphereOctantMirrored,
        Shape::SphereOctantMirrored => Shape::SphereOctant,
        primitive => primitive,
    };
    if let Some(mesh) = &mut copy.fracture_mesh { Arc::make_mut(mesh).reflect(axis); }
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
                let mut cell = piece(
                    source,
                    &format!(" - Cell {:02}", pieces.len() + 1),
                    (lo + hi) * 0.5,
                    hi - lo,
                    true,
                )?;
                let edge = Vec3::from(source.size) * 0.5;
                cell.fracture_mesh = Some(Arc::new(Mesh::rectangular(std::array::from_fn(|axis| [lo[axis] > -edge[axis] + 1e-6, hi[axis] < edge[axis] - 1e-6]))));
                pieces.push(cell);
            }
        }
    }
    Ok(pieces)
}

/// The shape-specific authoring choices available in Fracture Mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    Grid([u8; 3]),
    Voronoi { sites: u8, seed: u32 },
    Plane { axis: usize, fraction: f32 },
    Brick([u8; 3]),
    Octants,
}

impl Pattern {
    pub fn generate(self, source: &Object) -> Result<Vec<Object>, &'static str> {
        match self {
            Self::Grid(cells) => fracture_box(source, cells),
            Self::Voronoi { sites, seed } => fracture_voronoi(source, sites, seed),
            Self::Plane { axis, fraction } => {
                let mut pieces = split_box(source, axis, fraction)?;
                for (i, p) in pieces.iter_mut().enumerate() {
                    p.dynamic = true;
                    p.fracture_mesh = Some(Arc::new(Mesh::rectangular(std::array::from_fn(|wall| [wall == axis && i == 1, wall == axis && i == 0]))));
                }
                Ok(pieces.into())
            }
            Self::Brick(cells) => brick_box(source, cells),
            Self::Octants => fracture_sphere(source),
        }
    }
}

pub fn fracture_voronoi(source: &Object, sites: u8, seed: u32) -> Result<Vec<Object>, &'static str> {
    require_box(source)?;
    if !(2..=24).contains(&sites) { return Err("Choose between 2 and 24 solid cells."); }
    let size = Vec3::from(source.size);
    crate::fracture_mesh::voronoi(sites, seed, size).into_iter().enumerate()
        .map(|(i, (center, size_ratio, mesh))| {
            if !mesh.valid() { return Err("This seed produced a degenerate cell. Try another seed."); }
            let mut cell = piece(source, &format!(" - Shard {:02}", i + 1), center * size, size_ratio * size, true)?;
            cell.collision_shape = crate::scene::CollisionShape::Automatic;
            cell.fracture_mesh = Some(Arc::new(mesh));
            Ok(cell)
        }).collect()
}

fn brick_box(source: &Object, [nx, ny, nz]: [u8; 3]) -> Result<Vec<Object>, &'static str> {
    require_box(source)?;
    if !(2..=4).contains(&nx) || !(2..=4).contains(&ny) || !(1..=4).contains(&nz) {
        return Err("Choose at least two bricks across and two rows, up to four per axis.");
    }
    let d = Vec3::from(source.size);
    let step = d / Vec3::new(nx.into(), ny.into(), nz.into());
    let seam = (step.min_element() * 0.005).min(0.002);
    let mut pieces = Vec::new();
    for z in 0..nz {
        for y in 0..ny {
            let mut cuts = vec![0.];
            if y % 2 == 0 {
                cuts.extend((1..nx).map(f32::from));
            } else {
                cuts.extend((0..nx).map(|x| f32::from(x) + 0.5));
            }
            cuts.push(f32::from(nx));
            for bounds in cuts.windows(2) {
                let lo = Vec3::new(bounds[0], y.into(), z.into()) * step;
                let hi = Vec3::new(bounds[1], f32::from(y + 1), f32::from(z + 1)) * step;
                let trim_lo = Vec3::new(
                    (bounds[0] > 0.) as u8 as f32,
                    (y > 0) as u8 as f32,
                    (z > 0) as u8 as f32,
                ) * seam;
                let trim_hi = Vec3::new(
                    (bounds[1] < f32::from(nx)) as u8 as f32,
                    (y + 1 < ny) as u8 as f32,
                    (z + 1 < nz) as u8 as f32,
                ) * seam;
                let lo = lo + trim_lo;
                let hi = hi - trim_hi;
                let mut cell = piece(
                    source,
                    &format!(" - Brick {:02}", pieces.len() + 1),
                    (lo + hi - d) * 0.5,
                    hi - lo,
                    true,
                )?;
                cell.fracture_mesh = Some(Arc::new(Mesh::rectangular(std::array::from_fn(|axis| [lo[axis] > 1e-6, hi[axis] < d[axis] - 1e-6]))));
                pieces.push(cell);
            }
        }
    }
    Ok(pieces)
}

/// Fracture into eight capped curved octants around the actor's local axes.
/// Each shard has its own centered body and a tiny outward seam for collision.
pub fn fracture_sphere(source: &Object) -> Result<Vec<Object>, &'static str> {
    if source.shape != Shape::Sphere || !valid_source(source) {
        return Err("Choose an intact sphere with a valid transform.");
    }
    let mut pieces = Vec::with_capacity(8);
    for bits in 0..8 {
        let signs = Vec3::from_array(std::array::from_fn(|i| {
            if bits & (1 << i) != 0 {
                -1.
            } else {
                1.
            }
        }));
        let size = Vec3::from(source.size);
        let clearance = (size.x * 0.001).min(0.001);
        let mut child = piece(
            source,
            &format!(" - Shard {:02}", bits + 1),
            signs * (size * OCTANT_ORIGIN + Vec3::splat(clearance)),
            size,
            true,
        )?;
        let parity = signs.x * signs.y * signs.z;
        child.shape = if parity > 0. {
            Shape::SphereOctant
        } else {
            Shape::SphereOctantMirrored
        };
        let proper = signs * child.shape.sphere_octant_sign().unwrap();
        let basis = Mat3::from_diagonal(proper);
        let q = source.orientation() * Quat::from_mat3(&basis);
        let (x, y, z) = q.to_euler(EulerRot::XYZ);
        child.rotation = [x.to_degrees(), y.to_degrees(), z.to_degrees()];
        pieces.push(child);
    }
    Ok(pieces)
}

/// The same watertight geometry drives GPU rendering and convex hull collision.
/// Smooth radial normals on the sphere, flat normals on the three cut faces.
pub fn sphere_octant_mesh(sign: Vec3) -> Vec<[(Vec3, Vec3); 3]> {
    const N: usize = 16;
    let angle = |i: usize| i as f32 * std::f32::consts::FRAC_PI_2 / N as f32;
    let ring = |lat, lon| {
        let (a, b) = (angle(lat), angle(lon));
        Vec3::new(
            if lon == N { 0. } else { a.sin() * b.cos() },
            if lat == N { 0. } else { a.cos() },
            a.sin() * b.sin(),
        )
    };
    let mut triangles = Vec::new();
    let mut emit = |vertices: [Vec3; 3], normal: Option<Vec3>| {
        let mut tri = vertices.map(|v| {
            (
                sign * (v * 0.5 - Vec3::splat(OCTANT_ORIGIN)),
                sign * normal.unwrap_or(v),
            )
        });
        let cross = (tri[1].0 - tri[0].0).cross(tri[2].0 - tri[0].0);
        if cross.length_squared() > 1e-14 {
            if cross.dot(tri[0].1 + tri[1].1 + tri[2].1) < 0. {
                tri.swap(1, 2);
            }
            triangles.push(tri);
        }
    };
    for i in 0..N {
        for j in 0..N {
            let (a, b, c, d) = (
                ring(i, j),
                ring(i + 1, j),
                ring(i + 1, j + 1),
                ring(i, j + 1),
            );
            emit([a, b, c], None);
            emit([a, c, d], None);
        }
        emit([Vec3::ZERO, ring(i, N), ring(i + 1, N)], Some(Vec3::NEG_X));
        emit([Vec3::ZERO, ring(N, i), ring(N, i + 1)], Some(Vec3::NEG_Y));
        emit([Vec3::ZERO, ring(i, 0), ring(i + 1, 0)], Some(Vec3::NEG_Z));
    }
    triangles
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
    fn saved_sphere_shards_reconstruct_rotated_surface_with_caps_and_correct_picking() {
        use std::collections::BTreeMap;
        let mut source = rotated_box();
        source.shape = Shape::Sphere;
        source.size = [4.; 3];
        source.set_key(10);
        let pieces = fracture_sphere(&source).unwrap();
        assert_eq!(pieces.len(), 8);
        assert!(fracture_sphere(&pieces[0]).is_err());
        for (bits, shard) in pieces.iter().enumerate() {
            let expected = Vec3::from_array(std::array::from_fn(|i| {
                if bits & (1 << i) != 0 {
                    -1.
                } else {
                    1.
                }
            }));
            let sign = shard.shape.sphere_octant_sign().unwrap();
            let vertices = sphere_octant_mesh(sign);
            let point_key = |p: Vec3| (p * 1e6).round().to_array().map(|x| x as i32);
            let mut edges = BTreeMap::new();
            let mut signed_volume = 0.;
            for tri in vertices {
                let [a, b, c] = tri.map(|(p, _)| p);
                signed_volume += a.dot(b.cross(c)) / 6.;
                for (p, q) in [(a, b), (b, c), (c, a)] {
                    let mut edge = [point_key(p), point_key(q)];
                    edge.sort();
                    *edges.entry(edge).or_insert(0) += 1;
                }
                for (point, normal) in tri {
                    let source_local = source.orientation().inverse()
                        * (shard.model().transform_point3(point) - Vec3::from(source.position));
                    assert!((source_local * expected).min_element() >= 0.00098);
                    if !normal.abs().to_array().contains(&1.) {
                        assert!((source_local.length() - 2.).abs() < 0.002);
                    }
                }
            }
            assert!(edges.values().all(|n| *n == 2));
            assert!((signed_volume - std::f32::consts::PI / 48.).abs() < 0.001);
            let approach = source.orientation() * expected.normalize();
            let center = Vec3::from(source.position);
            assert!(
                (shard.hit(center + approach * 8., -approach, None).unwrap() - 6.).abs() < 0.002
            );
            assert!(shard.hit(center - approach * 8., -approach, None).is_none());
            assert!(shard.dynamic && shard.keys.is_empty());
        }
        let mut scene = Scene::example();
        scene.objects = pieces;
        scene.validate().unwrap();
        let reopened: Scene =
            serde_json::from_str(&serde_json::to_string(&scene).unwrap()).unwrap();
        reopened.validate().unwrap();
        assert_eq!(reopened, scene);
    }

    #[test]
    fn brick_staggers_adjacent_rows_and_keeps_pieces_in_the_source_bounds() {
        let mut source = Object::new(Shape::Box, 1, Vec3::new(-6., 8., 5.));
        source.size = [4., 3., 5.];
        source.rotation = [30., -45., 10.];
        let pattern = Pattern::Brick([3, 2, 2]);
        let pieces = pattern.generate(&source).unwrap();
        assert_eq!(pieces.len(), 14);
        assert_eq!(pieces, pattern.generate(&source).unwrap());
        let local = |p: &Object| {
            source.orientation().inverse() * (Vec3::from(p.position) - Vec3::from(source.position))
        };
        let half = Vec3::from(source.size) * 0.5;
        for p in &pieces {
            let margin = local(p).abs() + Vec3::from(p.size) * 0.5 - half;
            assert!(margin.max_element() < 1e-5 && p.dynamic);
        }
        assert!(pieces[3].size[0] < pieces[0].size[0] * 0.51);
        assert!(local(&pieces[3]).y > local(&pieces[0]).y);
        for (i, a) in pieces.iter().enumerate() {
            for b in &pieces[i + 1..] {
                let separation =
                    (local(a) - local(b)).abs() - (Vec3::from(a.size) + Vec3::from(b.size)) * 0.5;
                assert!(separation.max_element() >= -1e-5);
            }
        }
    }

    #[test]
    fn planar_cut_uses_local_axis_and_authored_fraction() {
        let mut source = Object::new(Shape::Box, 1, Vec3::new(1., 4., 3.));
        source.rotation = [22., 12., -9.];
        source.size = [8., 12., 6.];
        source.dynamic = false;
        let pieces = Pattern::Plane {
            axis: 1,
            fraction: 0.25,
        }
        .generate(&source)
        .unwrap();
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0].size, [8., 3., 6.]);
        assert_eq!(pieces[1].size, [8., 9., 6.]);
        assert!(pieces
            .iter()
            .all(|p| p.dynamic && p.rotation == source.rotation));
        let step = Vec3::from(pieces[1].position) - Vec3::from(pieces[0].position);
        assert!((step - source.orientation() * (Vec3::Y * 6.)).length() < 1e-5);
        assert!(Pattern::Plane {
            axis: 8,
            fraction: 0.25
        }
        .generate(&source)
        .is_err());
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

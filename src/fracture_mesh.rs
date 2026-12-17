//! Closed convex fracture solids in normalized actor coordinates.
use glam::{DVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MIN_BREAK_IMPULSE: f32 = 0.01;
pub const MAX_BREAK_IMPULSE: f32 = 10_000_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bond {
    pub group: u32,
    pub break_impulse: f32,
}

impl Bond {
    pub fn valid(self) -> bool {
        self.group != 0 && (MIN_BREAK_IMPULSE..=MAX_BREAK_IMPULSE).contains(&self.break_impulse)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    /// Ordered counterclockwise from outside the solid.
    pub vertices: Vec<[f32; 3]>,
    pub interior: bool,
}

impl Face {
    pub fn normal(&self) -> Vec3 {
        let p = Vec3::from_array(self.vertices[0]);
        let sum = self.vertices[1..].windows(2).fold(Vec3::ZERO, |a, b| {
            a + (Vec3::from_array(b[0]) - p).cross(Vec3::from_array(b[1]) - p)
        });
        sum.normalize_or_zero()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    pub faces: Vec<Face>,
}

impl Mesh {
    pub fn valid(&self) -> bool {
        if !(4..=64).contains(&self.faces.len()) {
            return false;
        }
        let mut points: Vec<Vec3> = Vec::new();
        let mut edges = BTreeMap::<(usize, usize), (u8, i8)>::new();
        let mut planes = Vec::new();
        for face in &self.faces {
            if !(3..=64).contains(&face.vertices.len()) {
                return false;
            }
            let normal = face.normal();
            if !normal.is_finite() || normal == Vec3::ZERO {
                return false;
            }
            let d = normal.dot(face.vertices[0].into());
            let mut loop_ids = Vec::new();
            for vertex in &face.vertices {
                let p = Vec3::from_array(*vertex);
                if !p.is_finite()
                    || p.abs().max_element() > 0.5001
                    || (normal.dot(p) - d).abs() > 2e-5
                {
                    return false;
                }
                let index = points
                    .iter()
                    .position(|v| v.abs_diff_eq(p, 2e-6))
                    .unwrap_or_else(|| {
                        points.push(p);
                        points.len() - 1
                    });
                if loop_ids.contains(&index) {
                    return false;
                }
                loop_ids.push(index);
            }
            for k in 0..loop_ids.len() {
                let a = loop_ids[k];
                let b = loop_ids[(k + 1) % loop_ids.len()];
                // Every vertex must be on the interior side of each edge in the
                // plane; this catches reflex corners and winding through a star.
                let direction = (points[b] - points[a]).normalize_or_zero();
                if loop_ids
                    .iter()
                    .any(|&vertex| direction.cross(points[vertex] - points[a]).dot(normal) < -2e-6)
                {
                    return false;
                }
                let edge = edges.entry((a.min(b), a.max(b))).or_default();
                if edge.0 == 2 {
                    return false;
                }
                edge.0 += 1;
                edge.1 += if a < b { 1 } else { -1 };
            }
            planes.push((normal, d));
        }
        edges.values().all(|edge| *edge == (2, 0))
            && planes
                .iter()
                .all(|(n, d)| points.iter().all(|p| n.dot(*p) <= *d + 2e-5))
            && self.volume() > 1e-6
    }

    pub fn volume(&self) -> f32 {
        self.faces
            .iter()
            .map(|face| {
                let p = Vec3::from_array(face.vertices[0]);
                face.vertices[1..]
                    .windows(2)
                    .map(|w| p.dot(Vec3::from_array(w[0]).cross(Vec3::from_array(w[1]))))
                    .sum::<f32>()
            })
            .sum::<f32>()
            / 6.
    }

    pub fn ray_interval(&self, origin: Vec3, direction: Vec3) -> Option<(f32, f32)> {
        let mut near = f32::NEG_INFINITY;
        let mut far = f32::INFINITY;
        for face in &self.faces {
            let n = face.normal();
            let t = n.dot(Vec3::from_array(face.vertices[0]) - origin);
            let facing = n.dot(direction);
            if facing.abs() < 1e-8 {
                if t < 0. {
                    return None;
                }
            } else if facing < 0. {
                near = near.max(t / facing);
            } else {
                far = far.min(t / facing);
            }
        }
        Some((near, far))
    }

    pub fn vertices(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.faces
            .iter()
            .flat_map(|face| face.vertices.iter().copied())
            .map(Vec3::from_array)
    }

    pub fn triangle_count(&self) -> usize {
        self.faces.iter().map(|face| face.vertices.len() - 2).sum()
    }

    pub fn reflect(&mut self, axis: usize) {
        for face in &mut self.faces {
            for p in &mut face.vertices {
                p[axis] = -p[axis];
            }
            face.vertices.reverse();
        }
    }

    pub fn rectangular(interior: [[bool; 2]; 3]) -> Self {
        let faces = cube()
            .into_iter()
            .enumerate()
            .map(|(i, face)| Face {
                vertices: face
                    .vertices
                    .into_iter()
                    .map(|v| v.as_vec3().to_array())
                    .collect(),
                interior: interior[i / 2][i % 2],
            })
            .collect();
        Self { faces }
    }
}

struct Polygon {
    vertices: Vec<DVec3>,
    interior: bool,
}

fn cube() -> Vec<Polygon> {
    let mut polys = Vec::new();
    for axis in 0..3 {
        for sign in [-1., 1.] {
            let mut vertices = Vec::new();
            for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                let mut p = DVec3::ZERO;
                p[axis] = sign * 0.5;
                p[(axis + 1) % 3] = u;
                p[(axis + 2) % 3] = v;
                vertices.push(p);
            }
            if sign < 0. {
                vertices.reverse();
            }
            polys.push(Polygon {
                vertices,
                interior: false,
            });
        }
    }
    polys
}

fn append(vertices: &mut Vec<DVec3>, point: DVec3) {
    if vertices.last().is_none_or(|v| !v.abs_diff_eq(point, 1e-10)) {
        vertices.push(point);
    }
}

// Clip each outward-wound face and cap the cross-section on the same plane.
// Adjacent cells use opposite normals: they produce matching interior faces.
fn clip(polys: &mut Vec<Polygon>, n: DVec3, d: f64) {
    let mut cut = Vec::<DVec3>::new();
    let mut clipped = Vec::new();
    for face in polys.drain(..) {
        let mut next = Vec::new();
        let mut a = *face.vertices.last().unwrap();
        let mut da = n.dot(a) - d;
        for b in face.vertices {
            let db = n.dot(b) - d;
            if (da <= 0.) != (db <= 0.) {
                let cross = a.lerp(b, da / (da - db));
                append(&mut next, cross);
                if !cut.iter().any(|v| v.abs_diff_eq(cross, 1e-10)) {
                    cut.push(cross);
                }
            }
            if db <= 0. {
                append(&mut next, b);
            }
            a = b;
            da = db;
        }
        if next.len() > 1 && next[0].abs_diff_eq(*next.last().unwrap(), 1e-10) {
            next.pop();
        }
        if next.len() >= 3 {
            clipped.push(Polygon {
                vertices: next,
                interior: face.interior,
            });
        }
    }
    if cut.len() >= 3 {
        let center = cut.iter().copied().sum::<DVec3>() / cut.len() as f64;
        let tangent = n
            .cross(if n.y.abs() < 0.8 { DVec3::Y } else { DVec3::X })
            .normalize();
        let bitangent = n.cross(tangent);
        let angle = |v: DVec3| (v - center).dot(bitangent).atan2((v - center).dot(tangent));
        cut.sort_by(|a, b| angle(*a).total_cmp(&angle(*b)));
        clipped.push(Polygon {
            vertices: cut,
            interior: true,
        });
    }
    *polys = clipped;
}

/// Deterministic, jittered and well-separated sites in normalized source space.
/// The physical size weights distinguish a long beam from a cube.
fn sites(count: u8, seed: u32, dimensions: DVec3) -> Vec<DVec3> {
    let mut state = u64::from(seed) + 1;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 40) as f64 / (1_u32 << 24) as f64 * 0.8 - 0.4
    };
    let mut sample = || DVec3::new(next(), next(), next());
    let mut seeds = vec![sample()];
    while seeds.len() < usize::from(count) {
        let best = (0..16)
            .map(|_| {
                let p = sample();
                let nearest = seeds
                    .iter()
                    .map(|v| ((p - *v) * dimensions).length_squared())
                    .fold(f64::INFINITY, f64::min);
                (p, nearest)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap()
            .0;
        seeds.push(best);
    }
    seeds
}

/// Returns each volume's AABB center and size in source-normalized coordinates.
pub fn voronoi(count: u8, seed: u32, dimensions: Vec3) -> Vec<(Vec3, Vec3, Mesh)> {
    let dimensions = dimensions.as_dvec3();
    let seeds = sites(count, seed, dimensions);
    let mut pieces = Vec::new();
    for (index, &s) in seeds.iter().enumerate() {
        let mut polygons = cube();
        for (i, &t) in seeds.iter().enumerate() {
            if i == index {
                continue;
            }
            let n = ((t - s) * dimensions * dimensions).normalize();
            clip(&mut polygons, n, n.dot((s + t) * 0.5));
        }
        let mut lo = DVec3::splat(f64::INFINITY);
        let mut hi = DVec3::splat(f64::NEG_INFINITY);
        for p in polygons
            .iter()
            .flat_map(|face| face.vertices.iter().copied())
        {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let d = hi - lo;
        let center = (hi + lo) * 0.5;
        let faces = polygons
            .into_iter()
            .map(|face| Face {
                vertices: face
                    .vertices
                    .into_iter()
                    .map(|p| ((p - center) / d).as_vec3().to_array())
                    .collect(),
                interior: face.interior,
            })
            .collect();
        pieces.push((center.as_vec3(), d.as_vec3(), Mesh { faces }));
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mesh_ops::Pattern,
        scene::{Object, Scene, Shape},
    };

    #[test]
    fn voronoi_shards_are_closed_convex_and_conserve_solid_volume() {
        for size in [Vec3::ONE, Vec3::new(8., 1.5, 2.), Vec3::new(1.2, 5., 3.3)] {
            for sites in [2, 8, 12, 24] {
                for seed in [0, 19, 109, 711] {
                    let cells = voronoi(sites, seed, size);
                    assert_eq!(cells.len(), usize::from(sites));
                    let mut volume = 0.;
                    for (_, extent, mesh) in cells {
                        assert!(mesh.valid(), "seed {seed}; sites {sites}; size {size}");
                        assert!(mesh.faces.iter().any(|f| f.interior));
                        assert!(mesh.faces.iter().all(|f| f.normal().is_normalized()));
                        volume += mesh.volume() * extent.x * extent.y * extent.z;
                    }
                    assert!((volume - 1.).abs() < 2e-5, "partition volume {volume}");
                }
            }
        }
    }

    #[test]
    fn grid_plane_and_brick_preserve_closed_volumes_and_internal_faces() {
        let mut source = Object::new(Shape::Box, 1, Vec3::Y * 3.);
        source.size = [4., 4., 4.];
        for pattern in [
            Pattern::Grid([3; 3]),
            Pattern::Plane {
                axis: 2,
                fraction: 0.41,
            },
            Pattern::Brick([3, 2, 2]),
        ] {
            for object in pattern.generate(&source).unwrap() {
                let mesh = object.fracture_mesh.unwrap();
                assert!(mesh.valid());
                assert!(mesh.faces.iter().any(|f| f.interior));
                assert_eq!(mesh.volume(), 1.);
            }
        }
    }

    #[test]
    fn solid_round_trip_picking_mirroring_and_open_face_rejection() {
        let mut scene = Scene::example();
        let mut source = Object::new(Shape::Box, 1, Vec3::new(1., 3., -2.));
        source.size = [4., 3., 3.];
        source.rotation = [13., 24., 33.];
        let pattern = Pattern::Voronoi {
            sites: 12,
            seed: 19,
        };
        scene.objects = pattern.generate(&source).unwrap();
        assert_eq!(scene.objects, pattern.generate(&source).unwrap());
        let data = serde_json::to_string(&scene).unwrap();
        assert_eq!(scene, Scene::parse(&data).unwrap());
        let o = &scene.objects[0];
        let mesh = o.fracture_mesh.as_ref().unwrap();
        let centroid = mesh.vertices().sum::<Vec3>() / mesh.vertices().count() as f32;
        let point = o.model().transform_point3(centroid);
        let ray = Vec3::new(-0.7, 0.4, 0.8).normalize();
        assert!(o.hit(point + ray * 10., -ray, None).is_some());
        let mirror = crate::mesh_ops::mirror_duplicate(o, 1).unwrap();
        assert!(mirror.fracture_mesh.as_ref().unwrap().valid());
        let broken = std::sync::Arc::make_mut(scene.objects[0].fracture_mesh.as_mut().unwrap());
        broken.faces.pop();
        assert!(scene.validate().is_err());
    }
}

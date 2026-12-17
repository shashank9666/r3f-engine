use glam::{vec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::ops::Range;

pub const SIDE: usize = 33;
const CELLS: usize = SIDE - 1;
pub const TILE_COUNT: usize = 4;
const TILE_CELLS: usize = CELLS / TILE_COUNT;
const HALF: f32 = 16.;
const BASE: f32 = -0.55;
const MIN: f32 = -8.;
const MAX: f32 = 14.;
const FOLIAGE_SIDE: usize = 24;
const SPACING: f32 = 2. * HALF / FOLIAGE_SIDE as f32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Brush {
    #[default]
    Off,
    Raise,
    Lower,
    Smooth,
    Flatten,
    PaintTrees,
    EraseTrees,
}

impl Brush {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Select",
            Self::Raise => "Raise",
            Self::Lower => "Lower",
            Self::Smooth => "Smooth",
            Self::Flatten => "Flatten",
            Self::PaintTrees => "Paint Trees",
            Self::EraseTrees => "Erase Trees",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Landscape {
    pub heights: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trees: Vec<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hlod_distance: Option<f32>,
}

impl Default for Landscape {
    fn default() -> Self {
        Self {
            heights: vec![BASE; SIDE * SIDE],
            trees: Vec::new(),
            hlod_distance: None,
        }
    }
}

pub struct LandscapeMesh {
    pub vertices: Vec<f32>,
    pub sections: [(Range<i32>, [u8; 3]); 3],
    pub chunks: Vec<TerrainChunk>,
    pub lod_distance: f32,
}

pub struct TerrainChunk {
    pub center: Vec3,
    pub near: [(Range<i32>, [u8; 3]); 3],
    pub far: [(Range<i32>, [u8; 3]); 3],
}

impl TerrainChunk {
    pub fn sections(&self, eye: Vec3, threshold: f32) -> &[(Range<i32>, [u8; 3]); 3] {
        let horizontal = Vec2::new(eye.x - self.center.x, eye.z - self.center.z).length();
        if horizontal > threshold {
            &self.far
        } else {
            &self.near
        }
    }
}

impl Landscape {
    pub fn outdoor() -> Self {
        let mut landscape = Self {
            hlod_distance: Some(25.),
            ..Self::default()
        };
        for z in 0..SIDE {
            for x in 0..SIDE {
                let p = Vec2::new(x as f32 - HALF, z as f32 - HALF);
                let ridge = ((p.length() - 5.) / 9.).clamp(0., 1.);
                let broad = 0.48
                    + 0.22 * (p.x * 0.29 + p.y * 0.18).sin()
                    + 0.17 * (p.x * 0.37 - p.y * 0.45).cos();
                let small = 0.19 * (p.x * 0.81).sin() * (p.y * 0.66 + 0.7).cos();
                landscape.heights[z * SIDE + x] = BASE + ridge * ridge * (5.1 * broad + small);
            }
        }
        landscape
    }

    pub fn tile_center(&self, x: usize, z: usize) -> Vec3 {
        self.point(
            x * TILE_CELLS + TILE_CELLS / 2,
            z * TILE_CELLS + TILE_CELLS / 2,
        )
    }

    pub fn valid(&self) -> bool {
        self.hlod_distance
            .is_none_or(|d| (10. ..=200.).contains(&d))
            && self.heights.len() == SIDE * SIDE
            && self
                .heights
                .iter()
                .all(|height| (MIN..=MAX).contains(height))
            && self
                .trees
                .iter()
                .all(|id| (*id as usize) < FOLIAGE_SIDE * FOLIAGE_SIDE)
            && self.trees.windows(2).all(|w| w[0] < w[1])
    }

    fn point(&self, x: usize, z: usize) -> Vec3 {
        vec3(x as f32 - HALF, self.heights[z * SIDE + x], z as f32 - HALF)
    }

    fn normal(&self, x: usize, z: usize) -> Vec3 {
        let dx = self.point((x + 1).min(CELLS), z) - self.point(x.saturating_sub(1), z);
        let dz = self.point(x, (z + 1).min(CELLS)) - self.point(x, z.saturating_sub(1));
        dz.cross(dx).normalize()
    }

    pub fn height(&self, pos: Vec2) -> Option<f32> {
        let g = pos + Vec2::splat(HALF);
        if !g.is_finite() || g.min_element() < 0. || g.max_element() > CELLS as f32 {
            return None;
        }
        let x = (g.x.floor() as usize).min(CELLS - 1);
        let z = (g.y.floor() as usize).min(CELLS - 1);
        let u = g.x - x as f32;
        let v = g.y - z as f32;
        let a = self.heights[z * SIDE + x];
        let b = self.heights[z * SIDE + x + 1];
        let c = self.heights[(z + 1) * SIDE + x];
        let d = self.heights[(z + 1) * SIDE + x + 1];
        Some(if u + v <= 1. {
            a + (b - a) * u + (c - a) * v
        } else {
            d + (c - d) * (1. - u) + (b - d) * (1. - v)
        })
    }

    pub fn faces() -> impl Iterator<Item = [u32; 3]> {
        (0..CELLS).flat_map(|z| {
            (0..CELLS).flat_map(move |x| {
                let a = (z * SIDE + x) as u32;
                let (b, c, d) = (a + 1, a + SIDE as u32, a + SIDE as u32 + 1);
                [[a, c, b], [b, c, d]]
            })
        })
    }

    pub fn points(&self) -> Vec<Vec3> {
        (0..SIDE)
            .flat_map(|z| (0..SIDE).map(move |x| self.point(x, z)))
            .collect()
    }

    pub fn ray_hit(&self, eye: Vec3, ray: Vec3) -> Option<Vec3> {
        let vertex = |id: u32| self.point(id as usize % SIDE, id as usize / SIDE);
        let mut closest = f32::INFINITY;
        for [a, b, c] in Self::faces() {
            let a = vertex(a);
            let e1 = vertex(b) - a;
            let e2 = vertex(c) - a;
            let p = ray.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-6 {
                continue;
            }
            let from = eye - a;
            let u = from.dot(p) / det;
            if !(0. ..=1.).contains(&u) {
                continue;
            }
            let q = from.cross(e1);
            let v = ray.dot(q) / det;
            if v < 0. || u + v > 1. {
                continue;
            }
            let t = e2.dot(q) / det;
            if t >= 0. && t < closest {
                closest = t;
            }
        }
        closest.is_finite().then(|| eye + ray * closest)
    }

    fn tree_cell(id: u16) -> (Vec2, f32) {
        let x = id as usize % FOLIAGE_SIDE;
        let z = id as usize / FOLIAGE_SIDE;
        // Stable sub-cell variation. Repainting the same location is idempotent.
        let h = (id as u32 + 217).wrapping_mul(1_664_525).rotate_left(13);
        let jitter =
            Vec2::new((h & 255) as f32, ((h >> 12) & 255) as f32) / 255. - Vec2::splat(0.5);
        let position = (Vec2::new(x as f32, z as f32) + Vec2::splat(0.5) + jitter * 0.55) * SPACING
            - Vec2::splat(HALF);
        (position, 1.35 + 1.25 * ((h >> 20) & 255) as f32 / 255.)
    }

    pub fn dab(&mut self, mode: Brush, center: Vec2, radius: f32, strength: f32, target: f32) {
        match mode {
            Brush::Off => return,
            Brush::PaintTrees => {
                for id in 0..(FOLIAGE_SIDE * FOLIAGE_SIDE) as u16 {
                    let (pos, _) = Self::tree_cell(id);
                    if pos.distance_squared(center) <= radius * radius {
                        if let Err(i) = self.trees.binary_search(&id) {
                            self.trees.insert(i, id);
                        }
                    }
                }
                return;
            }
            Brush::EraseTrees => {
                self.trees
                    .retain(|id| Self::tree_cell(*id).0.distance_squared(center) > radius * radius);
                return;
            }
            _ => {}
        }
        let snapshot = (mode == Brush::Smooth).then(|| self.heights.clone());
        for z in 0..SIDE {
            for x in 0..SIDE {
                let d = center.distance(Vec2::new(x as f32 - HALF, z as f32 - HALF)) / radius;
                if d >= 1. {
                    continue;
                }
                let w = (1. - d * d).powi(2) * strength;
                let i = z * SIDE + x;
                let h = self.heights[i];
                self.heights[i] = match mode {
                    Brush::Raise => h + w,
                    Brush::Lower => h - w,
                    Brush::Flatten => h + (target - h) * w.clamp(0., 1.),
                    Brush::Smooth => {
                        let source = snapshot.as_ref().unwrap();
                        let sum = source[z * SIDE + x.saturating_sub(1)]
                            + source[z * SIDE + (x + 1).min(CELLS)]
                            + source[z.saturating_sub(1) * SIDE + x]
                            + source[(z + 1).min(CELLS) * SIDE + x];
                        h + (sum * 0.25 - h) * w.clamp(0., 1.)
                    }
                    _ => h,
                }
                .clamp(MIN, MAX);
            }
        }
    }

    pub fn mesh(&self) -> LandscapeMesh {
        if let Some(distance) = self.hlod_distance {
            return self.chunked_mesh(distance);
        }
        let points = self.points();
        let normals: Vec<_> = (0..SIDE)
            .flat_map(|z| (0..SIDE).map(move |x| self.normal(x, z)))
            .collect();
        let mut vertices = Vec::new();
        let vertex = |out: &mut Vec<f32>, p: Vec3, n: Vec3| {
            out.extend(p.to_array());
            out.extend(n.to_array());
        };
        for face in Self::faces() {
            for id in face.map(|n| n as usize) {
                vertex(&mut vertices, points[id], normals[id]);
            }
        }
        let terrain_end = (vertices.len() / 6) as i32;
        let trees: Vec<_> = self
            .trees
            .iter()
            .map(|&id| {
                let (p, h) = Self::tree_cell(id);
                (vec3(p.x, self.height(p).unwrap_or(BASE), p.y), h)
            })
            .collect();
        for &(pos, h) in &trees {
            cone(&mut vertices, pos, h * 0.065, h * 0.7, 6);
        }
        let trunks_end = (vertices.len() / 6) as i32;
        for &(pos, h) in &trees {
            for (offset, radius, height) in
                [(0.27, 0.30, 0.55), (0.50, 0.245, 0.52), (0.72, 0.17, 0.42)]
            {
                cone(
                    &mut vertices,
                    pos + Vec3::Y * (offset * h),
                    radius * h,
                    height * h,
                    7,
                );
            }
        }
        let leaves_end = (vertices.len() / 6) as i32;
        LandscapeMesh {
            vertices,
            chunks: Vec::new(),
            lod_distance: 0.,
            sections: [
                (0..terrain_end, [109, 139, 80]),
                (terrain_end..trunks_end, [113, 78, 48]),
                (trunks_end..leaves_end, [47, 114, 75]),
            ],
        }
    }
    fn chunked_mesh(&self, distance: f32) -> LandscapeMesh {
        let mut mesh = LandscapeMesh {
            vertices: Vec::new(),
            sections: [(0..0, [0; 3]), (0..0, [0; 3]), (0..0, [0; 3])],
            chunks: Vec::new(),
            lod_distance: distance,
        };
        let normals: Vec<_> = (0..SIDE)
            .flat_map(|z| (0..SIDE).map(move |x| self.normal(x, z)))
            .collect();
        let draw_tri = |vertices: &mut Vec<f32>, tri: [(usize, usize); 3]| {
            for (x, z) in tri {
                vertices.extend(self.point(x, z).to_array());
                vertices.extend(normals[z * SIDE + x].to_array());
            }
        };
        for zt in 0..TILE_COUNT {
            for xt in 0..TILE_COUNT {
                let (x0, z0) = (xt * TILE_CELLS, zt * TILE_CELLS);
                let (x1, z1) = (x0 + TILE_CELLS, z0 + TILE_CELLS);
                let trees: Vec<_> = self
                    .trees
                    .iter()
                    .filter_map(|&id| {
                        let (p, h) = Self::tree_cell(id);
                        let c = p + Vec2::splat(HALF);
                        if c.x >= x0 as f32
                            && c.x < x1 as f32
                            && c.y >= z0 as f32
                            && c.y < z1 as f32
                        {
                            Some((vec3(p.x, self.height(p).unwrap_or(BASE), p.y), h))
                        } else {
                            None
                        }
                    })
                    .collect();
                let mut make_sections = |coarse: bool| {
                    let vertices = &mut mesh.vertices;
                    let start = (vertices.len() / 6) as i32;
                    let step = if coarse { 2 } else { 1 };
                    for z in (z0..z1).step_by(step) {
                        for x in (x0..x1).step_by(step) {
                            let (xe, ze) = (x + step, z + step);
                            let (a, b, c, d) = ((x, z), (xe, z), (x, ze), (xe, ze));
                            if coarse && (x == x0 || xe == x1 || z == z0 || ze == z1) {
                                // Keep full-resolution positions on tile boundaries.
                                // Triangulate a center fan only where the perimeter has midpoints.
                                let mut edge = vec![a];
                                if x == x0 {
                                    edge.push((x, z + 1));
                                }
                                edge.push(c);
                                if ze == z1 {
                                    edge.push((x + 1, ze));
                                }
                                edge.push(d);
                                if xe == x1 {
                                    edge.push((xe, z + 1));
                                }
                                edge.push(b);
                                if z == z0 {
                                    edge.push((x + 1, z));
                                }
                                for i in 0..edge.len() {
                                    draw_tri(
                                        vertices,
                                        [(x + 1, z + 1), edge[i], edge[(i + 1) % edge.len()]],
                                    );
                                }
                            } else {
                                draw_tri(vertices, [a, c, b]);
                                draw_tri(vertices, [b, c, d]);
                            }
                        }
                    }
                    let ground = (vertices.len() / 6) as i32;
                    for &(p, h) in &trees {
                        cone(vertices, p, h * 0.065, h * 0.7, if coarse { 4 } else { 6 });
                    }
                    let trunk = (vertices.len() / 6) as i32;
                    for &(p, h) in &trees {
                        if coarse {
                            cone(vertices, p + Vec3::Y * h * 0.25, h * 0.29, h * 0.89, 5);
                        } else {
                            for (offset, radius, height) in
                                [(0.27, 0.30, 0.55), (0.50, 0.245, 0.52), (0.72, 0.17, 0.42)]
                            {
                                cone(
                                    vertices,
                                    p + Vec3::Y * (offset * h),
                                    radius * h,
                                    height * h,
                                    7,
                                );
                            }
                        }
                    }
                    let leaves = (vertices.len() / 6) as i32;
                    [
                        (start..ground, [157, 144, 105]),
                        (ground..trunk, [113, 78, 48]),
                        (trunk..leaves, [47, 114, 75]),
                    ]
                };
                let near = make_sections(false);
                let far = make_sections(true);
                mesh.chunks.push(TerrainChunk {
                    center: self.tile_center(xt, zt),
                    near,
                    far,
                });
            }
        }
        mesh
    }
}

fn cone(out: &mut Vec<f32>, pos: Vec3, radius: f32, height: f32, sides: usize) {
    let point = |i: usize| {
        let angle = i as f32 / sides as f32 * std::f32::consts::TAU;
        pos + vec3(radius * angle.cos(), 0., radius * angle.sin())
    };
    for i in 0..sides {
        let (a, b, c) = (point(i), pos + Vec3::Y * height, point(i + 1));
        let n = (b - a).cross(c - a).normalize();
        for p in [a, b, c] {
            out.extend(p.to_array());
            out.extend(n.to_array());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brush_picking_and_physics_mesh_share_the_same_triangles() {
        let mut land = Landscape::default();
        land.dab(Brush::Raise, Vec2::ZERO, 4., 3., 0.);
        let p = Vec2::new(0.31, 0.53);
        let h = land.height(p).unwrap();
        assert!(h > 0.5);
        let hit = land.ray_hit(vec3(p.x, 15., p.y), -Vec3::Y).unwrap();
        assert!((hit.y - h).abs() < 1e-5);
        let higher = land.height(Vec2::ZERO).unwrap();
        land.dab(Brush::Smooth, Vec2::ZERO, 3., 1., 0.);
        assert!(land.height(Vec2::ZERO).unwrap() < higher);
        land.dab(Brush::Flatten, Vec2::ZERO, 3., 1., 1.);
        assert_eq!(land.height(Vec2::ZERO), Some(1.));
        land.dab(Brush::Lower, Vec2::ZERO, 3., 1., 0.);
        assert_eq!(land.height(Vec2::ZERO), Some(0.));
        assert!(land.valid());
    }
    #[test]
    fn foliage_dabs_are_repeatable_and_erase_only_the_brush_area() {
        let mut land = Landscape::default();
        land.dab(Brush::PaintTrees, Vec2::ZERO, 4., 1., 0.);
        land.dab(Brush::PaintTrees, Vec2::new(10., 0.), 3., 1., 0.);
        let painted = land.clone();
        land.dab(Brush::PaintTrees, Vec2::ZERO, 4., 1., 0.);
        assert_eq!(land, painted);
        assert!(land.mesh().sections[2].0.len() > 0);
        land.dab(Brush::EraseTrees, Vec2::ZERO, 4., 1., 0.);
        assert!(!land.trees.is_empty() && land.trees.len() < painted.trees.len());
        assert!(land.valid());
    }

    #[test]
    fn outdoor_chunks_reduce_geometry_and_keep_every_high_detail_edge_vertex() {
        let land = Landscape::outdoor();
        let mesh = land.mesh();
        assert_eq!(mesh.chunks.len(), TILE_COUNT * TILE_COUNT);
        let tile = &mesh.chunks[0];
        assert_eq!(tile.near[0].0.len(), TILE_CELLS * TILE_CELLS * 6);
        assert!(tile.far[0].0.len() < tile.near[0].0.len());
        let has = |sections: &[(Range<i32>, [u8; 3]); 3], point: Vec3| {
            sections[0]
                .0
                .clone()
                .any(|i| mesh.vertices[i as usize * 6..i as usize * 6 + 3] == point.to_array())
        };
        for z in 0..=TILE_CELLS {
            let point = land.point(TILE_CELLS, z);
            assert!(has(&mesh.chunks[0].far, point) && has(&mesh.chunks[1].near, point));
        }
        assert_eq!(tile.sections(tile.center, 25.)[0], tile.near[0]);
        assert_eq!(
            tile.sections(tile.center + Vec3::X * 100., 25.)[0],
            tile.far[0]
        );
    }
}

use glam::{vec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::ops::{Range, RangeInclusive};

pub const SIDE: usize = 33;
const CELLS: usize = SIDE - 1;
pub const TILE_COUNT: usize = 4;
pub const COMPONENT_CHOICES: [usize; 4] = [1, 2, 4, 8];
pub const SIZE_RANGE: RangeInclusive<f32> = 8. ..=512.;
pub const EDGE_DEPTH_RANGE: RangeInclusive<f32> = 0.25..=24.;
pub const CHECK_SIZE_RANGE: RangeInclusive<f32> = 0.02..=8.;
pub const GRID_STEP_RANGE: RangeInclusive<f32> = 0.1..=16.;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TerrainSurface {
    pub checker_size_m: f32,
    pub grid_step_m: f32,
    pub light_srgb: [u8; 3],
    pub dark_srgb: [u8; 3],
}

impl Default for TerrainSurface {
    fn default() -> Self {
        Self {
            checker_size_m: 0.20,
            grid_step_m: 1.,
            light_srgb: [154, 137, 118],
            dark_srgb: [140, 122, 104],
        }
    }
}

impl TerrainSurface {
    fn valid(self) -> bool {
        CHECK_SIZE_RANGE.contains(&self.checker_size_m) && GRID_STEP_RANGE.contains(&self.grid_step_m)
    }
    fn is_default(&self) -> bool { *self == Self::default() }
}

const DEFAULT_SIZE: f32 = 32.;
const BASE: f32 = -0.55;
const MIN: f32 = -8.;
const MAX: f32 = 14.;
const FOLIAGE_SIDE: usize = 24;
fn default_size() -> f32 {
    DEFAULT_SIZE
}

fn default_components() -> usize {
    TILE_COUNT
}

fn is_default_size(size: &f32) -> bool {
    *size == DEFAULT_SIZE
}

fn is_default_components(components: &usize) -> bool {
    *components == TILE_COUNT
}

fn is_false(value: &bool) -> bool {
    !*value
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Falloff {
    #[default]
    Smooth,
    Linear,
    Sphere,
    Tip,
}

impl Falloff {
    pub const ALL: [Self; 4] = [Self::Smooth, Self::Linear, Self::Sphere, Self::Tip];

    pub fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Linear => "Linear",
            Self::Sphere => "Sphere",
            Self::Tip => "Tip",
        }
    }

    fn weight(self, distance: f32, feather: f32) -> f32 {
        if distance >= 1. { return 0.; }
        let feather = feather.clamp(0., 1.);
        let inner = 1. - feather;
        if distance <= inner { return 1.; }
        let t = ((distance - inner) / feather).clamp(0., 1.);
        match self {
            Self::Smooth => 1. - soft01(t),
            Self::Linear => 1. - t,
            Self::Sphere => (1. - t * t).sqrt(),
            Self::Tip => 1. - (1. - (1. - t).powi(2)).sqrt(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct SculptProfile {
    pub falloff: Falloff,
    pub feather: f32,
    pub clay: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Landscape {
    pub heights: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trees: Vec<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hlod_distance: Option<f32>,
    #[serde(default = "default_size", skip_serializing_if = "is_default_size")]
    pub size_m: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth_m: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cliff_depth_m: Option<f32>,
    #[serde(
        default = "default_components",
        skip_serializing_if = "is_default_components"
    )]
    pub components: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pale_basin: bool,
    #[serde(default, skip_serializing_if = "TerrainSurface::is_default")]
    pub surface: TerrainSurface,
}

impl Default for Landscape {
    fn default() -> Self {
        Self {
            heights: vec![BASE; SIDE * SIDE],
            trees: Vec::new(),
            hlod_distance: None,
            size_m: DEFAULT_SIZE,
            depth_m: None,
            cliff_depth_m: None,
            components: TILE_COUNT,
            pale_basin: false,
            surface: TerrainSurface::default(),
        }
    }
}

pub struct LandscapeMesh {
    pub vertices: Vec<f32>,
    pub pale_ground: bool,
    pub terrain_grid: [f32; 4],
    pub surface: TerrainSurface,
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
    pub fn basin() -> Self {
        let mut landscape = Self {
            size_m: 96.,
            hlod_distance: Some(89.),
            pale_basin: true,
            ..Self::default()
        };
        for z in 0..SIDE {
            for x in 0..SIDE {
                let p = Vec2::new(x as f32, z as f32) / (CELLS as f32 * 0.5) - Vec2::ONE;
                // A clear staging floor gives way to broken foothills, not a circular wall.
                // Warp in two independent directions; reuse world coordinates across all tiles.
                let q = p + 0.19 * Vec2::new(
                    basin_noise(p * 2.8 + Vec2::new(4.3, 1.7)) - 0.5,
                    basin_noise(p * 3.1 + Vec2::new(-6.7, 2.8)) - 0.5,
                );
                let r = (q * Vec2::new(0.91, 1.04)).length();
                let shoulder = soft01((r - 0.49) / 0.48);
                let broad = basin_noise(q * 3.4 + Vec2::new(9.1, 5.4));
                let folds = basin_noise(q * Vec2::new(7.8, 10.3) + Vec2::new(0.3, -4.6));
                let crest = (1.0 - (2.0 * folds - 1.0).abs()).powi(2);
                let fine = basin_noise(q * 13.1 + Vec2::new(3.4, 2.2));
                let ridge = 0.35 + 9.7 * broad.powi(2) + 2.1 * crest + 0.72 * fine;
                let floor = (broad - 0.5) * soft01(p.length() / 0.5) * 0.075;
                landscape.heights[z * SIDE + x] = floor + shoulder * ridge;
            }
        }
        landscape.heights[(CELLS / 2) * SIDE + CELLS / 2] = 0.0;
        landscape
    }

    pub fn tile_count(&self) -> usize {
        self.components
    }

    pub fn footprint(&self) -> Vec2 {
        Vec2::new(self.size_m, self.depth_m.unwrap_or(self.size_m))
    }

    fn grid_uniform(&self) -> [f32; 4] {
        let size = self.footprint();
        let half = size * 0.5;
        let tile = size / self.tile_count() as f32;
        [half.x, half.y, tile.x, tile.y]
    }

    pub fn component_size_m(&self) -> f32 {
        self.size_m / self.tile_count() as f32
    }

    pub fn set_component_size_m(&mut self, width: f32) {
        if width.is_finite() {
            self.size_m = (width * self.tile_count() as f32).clamp(*SIZE_RANGE.start(), *SIZE_RANGE.end());
        }
    }

    fn tile_cells(&self) -> usize {
        CELLS / self.tile_count()
    }

    pub fn tile_center(&self, x: usize, z: usize) -> Vec3 {
        let cells = self.tile_cells();
        let x = x.min(self.tile_count() - 1);
        let z = z.min(self.tile_count() - 1);
        self.point(x * cells + cells / 2, z * cells + cells / 2)
    }

    fn point_xz(&self, x: usize, z: usize) -> Vec2 {
        (Vec2::new(x as f32, z as f32) / CELLS as f32 - Vec2::splat(0.5)) * self.footprint()
    }

    fn world_to_grid(&self, pos: Vec2) -> Vec2 {
        (pos / self.footprint() + Vec2::splat(0.5)) * CELLS as f32
    }

    pub fn valid(&self) -> bool {
        SIZE_RANGE.contains(&self.size_m)
            && self.depth_m.is_none_or(|v| SIZE_RANGE.contains(&v))
            && self.cliff_depth_m.is_none_or(|v| EDGE_DEPTH_RANGE.contains(&v))
            && self.surface.valid()
            && COMPONENT_CHOICES.contains(&self.components)
            && self
                .hlod_distance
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
        let p = self.point_xz(x, z);
        vec3(p.x, self.heights[z * SIDE + x], p.y)
    }

    fn normal(&self, x: usize, z: usize) -> Vec3 {
        let dx = self.point((x + 1).min(CELLS), z) - self.point(x.saturating_sub(1), z);
        let dz = self.point(x, (z + 1).min(CELLS)) - self.point(x, z.saturating_sub(1));
        dz.cross(dx).normalize()
    }

    pub fn height(&self, pos: Vec2) -> Option<f32> {
        if !pos.is_finite() || pos.abs().cmpgt(self.footprint() * 0.5).any() {
            return None;
        }
        let g = self
            .world_to_grid(pos)
            .clamp(Vec2::ZERO, Vec2::splat(CELLS as f32));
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

    fn perimeter() -> impl Iterator<Item = (usize, usize)> {
        (0..CELLS).map(|x| (x, 0))
            .chain((0..CELLS).map(|z| (CELLS, z)))
            .chain((1..=CELLS).rev().map(|x| (x, CELLS)))
            .chain((1..=CELLS).rev().map(|z| (0, z)))
    }

    pub fn cliff_floor(&self) -> Option<f32> {
        self.cliff_depth_m.map(|d| {
            self.heights.iter().copied().fold(f32::INFINITY, f32::min) - d
        })
    }

    pub fn collision_mesh(&self) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let mut points = self.points();
        let mut triangles: Vec<_> = Self::faces().collect();
        if let Some(floor) = self.cliff_floor() {
            let rim: Vec<_> = Self::perimeter().map(|(x, z)| (z * SIDE + x) as u32).collect();
            let start = points.len() as u32;
            for &top in &rim {
                let mut p = points[top as usize];
                p.y = floor;
                points.push(p);
            }
            for (i, &a) in rim.iter().enumerate() {
                let j = (i + 1) % rim.len();
                let (b, c, d) = (rim[j], start + i as u32, start + j as u32);
                triangles.extend([[a, b, c], [b, d, c]]);
            }
        }
        (points, triangles)
    }

    fn draw_cliff(&self, vertices: &mut Vec<f32>, x0: usize, z0: usize, x1: usize, z1: usize) {
        let Some(floor) = self.cliff_floor() else { return; };
        let mut quad = |(ax, az), (bx, bz)| {
            let a = self.point(ax, az);
            let b = self.point(bx, bz);
            let (mut c, mut d) = (a, b);
            c.y = floor;
            d.y = floor;
            let n = (b - a).cross(Vec3::NEG_Y).normalize();
            for p in [a, b, c, b, d, c] {
                vertices.extend(p.to_array());
                vertices.extend(n.to_array());
            }
        };
        if z0 == 0 { for x in x0..x1 { quad((x, 0), (x + 1, 0)); } }
        if x1 == CELLS { for z in z0..z1 { quad((CELLS, z), (CELLS, z + 1)); } }
        if z1 == CELLS { for x in x0..x1 { quad((x + 1, CELLS), (x, CELLS)); } }
        if x0 == 0 { for z in z0..z1 { quad((0, z + 1), (0, z)); } }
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

    fn tree_cell(&self, id: u16) -> (Vec2, f32) {
        let x = id as usize % FOLIAGE_SIDE;
        let z = id as usize / FOLIAGE_SIDE;
        // Stable sub-cell variation. Repainting the same location is idempotent.
        let h = (id as u32 + 217).wrapping_mul(1_664_525).rotate_left(13);
        let jitter =
            Vec2::new((h & 255) as f32, ((h >> 12) & 255) as f32) / 255. - Vec2::splat(0.5);
        let position = ((Vec2::new(x as f32, z as f32) + Vec2::splat(0.5) + jitter * 0.55)
            * (self.footprint() / FOLIAGE_SIDE as f32))
            - self.footprint() * 0.5;
        (position, 1.35 + 1.25 * ((h >> 20) & 255) as f32 / 255.)
    }

    #[cfg(test)]
    pub fn dab(&mut self, mode: Brush, center: Vec2, radius: f32, strength: f32, target: f32) {
        self.stamp(mode, center, radius, strength, target, None);
    }

    pub fn stamp(&mut self, mode: Brush, center: Vec2, radius: f32, strength: f32, target: f32, profile: Option<SculptProfile>) {
        if !center.is_finite()
            || !radius.is_finite()
            || radius <= 0.
            || !strength.is_finite()
            || !target.is_finite()
        {
            return;
        }
        match mode {
            Brush::Off => return,
            Brush::PaintTrees => {
                for id in 0..(FOLIAGE_SIDE * FOLIAGE_SIDE) as u16 {
                    let (pos, _) = self.tree_cell(id);
                    if pos.distance_squared(center) <= radius * radius {
                        if let Err(i) = self.trees.binary_search(&id) {
                            self.trees.insert(i, id);
                        }
                    }
                }
                return;
            }
            Brush::EraseTrees => {
                let removal = self
                    .trees
                    .iter()
                    .copied()
                    .filter(|id| self.tree_cell(*id).0.distance_squared(center) <= radius * radius)
                    .collect::<Vec<_>>();
                for id in removal {
                    if let Ok(index) = self.trees.binary_search(&id) {
                        self.trees.remove(index);
                    }
                }
                return;
            }
            _ => {}
        }
        let snapshot = (mode == Brush::Smooth).then(|| self.heights.clone());
        let clay_plane = if profile.is_some_and(|p| p.clay) && matches!(mode, Brush::Raise | Brush::Lower) {
            // Deposit toward a local tangent estimated from the shared heightfield,
            // filling low (or shaving high) samples without piling onto peaks.
            let span = (radius * 0.23).max(self.footprint().min_element() / CELLS as f32);
            let center_height = self.height(center).unwrap_or(target);
            let h = |offset| self.height(center + offset).unwrap_or(center_height);
            let slope = Vec2::new(h(Vec2::X * span) - h(-Vec2::X * span),
                                  h(Vec2::Y * span) - h(-Vec2::Y * span)) / (2. * span);
            Some((center_height, slope))
        } else { None };
        for z in 0..SIDE {
            for x in 0..SIDE {
                let d = center.distance(self.point_xz(x, z)) / radius;
                if d >= 1. {
                    continue;
                }
                let influence = profile.map_or_else(|| (1. - d * d).powi(2), |p| p.falloff.weight(d, p.feather));
                let w = influence * strength;
                let i = z * SIDE + x;
                let h = self.heights[i];
                self.heights[i] = match mode {
                    Brush::Raise | Brush::Lower if clay_plane.is_some() => {
                        let (base, slope) = clay_plane.unwrap();
                        let plane = base + slope.dot(self.point_xz(x, z) - center);
                        let direction = if mode == Brush::Raise { 1. } else { -1. };
                        let goal = plane + direction * strength;
                        let change = (direction * (goal - h)).clamp(0., strength * 3.);
                        h + direction * change * influence
                    }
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
        if self.hlod_distance.is_some() || self.tile_count() != TILE_COUNT {
            return self.chunked_mesh(self.hlod_distance);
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
        self.draw_cliff(&mut vertices, 0, 0, CELLS, CELLS);
        let terrain_end = (vertices.len() / 6) as i32;
        let trees: Vec<_> = self
            .trees
            .iter()
            .map(|&id| {
                let (p, h) = self.tree_cell(id);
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
            pale_ground: self.pale_basin,
            terrain_grid: self.grid_uniform(),
            surface: self.surface,
            chunks: Vec::new(),
            lod_distance: 0.,
            sections: [
                (
                    0..terrain_end,
                    if self.pale_basin {
                        [194, 178, 145]
                    } else {
                        [109, 139, 80]
                    },
                ),
                (terrain_end..trunks_end, [113, 78, 48]),
                (trunks_end..leaves_end, [47, 114, 75]),
            ],
        }
    }
    fn chunked_mesh(&self, distance: Option<f32>) -> LandscapeMesh {
        let mut mesh = LandscapeMesh {
            pale_ground: self.pale_basin,
            terrain_grid: self.grid_uniform(),
            surface: self.surface,
            vertices: Vec::new(),
            sections: [(0..0, [0; 3]), (0..0, [0; 3]), (0..0, [0; 3])],
            chunks: Vec::new(),
            lod_distance: distance.unwrap_or(f32::INFINITY),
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
        let cells = self.tile_cells();
        for zt in 0..self.tile_count() {
            for xt in 0..self.tile_count() {
                let (x0, z0) = (xt * cells, zt * cells);
                let (x1, z1) = (x0 + cells, z0 + cells);
                let trees: Vec<_> = self
                    .trees
                    .iter()
                    .filter_map(|&id| {
                        let (p, h) = self.tree_cell(id);
                        let c = self.world_to_grid(p);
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
                // Keep the same terrain triangles, normals, and buffer range for
                // every proxy state. At 32 x 32 quads, switching surfaces costs
                // visible shading/pop while saving little; only foliage needs LOD.
                let start = (mesh.vertices.len() / 6) as i32;
                for z in z0..z1 {
                    for x in x0..x1 {
                        let (a, b, c, d) = ((x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1));
                        draw_tri(&mut mesh.vertices, [a, c, b]);
                        draw_tri(&mut mesh.vertices, [b, c, d]);
                    }
                }
                self.draw_cliff(&mut mesh.vertices, x0, z0, x1, z1);
                let ground = (mesh.vertices.len() / 6) as i32;
                let color = if self.pale_basin {
                    [194, 178, 145]
                } else {
                    [109, 139, 80]
                };
                let mut make_sections = |coarse: bool| {
                    let vertices = &mut mesh.vertices;
                    let foliage_start = (vertices.len() / 6) as i32;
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
                        (start..ground, color),
                        (foliage_start..trunk, [113, 78, 48]),
                        (trunk..leaves, [47, 114, 75]),
                    ]
                };
                let near = make_sections(false);
                let far = if distance.is_some() && !trees.is_empty() {
                    make_sections(true)
                } else {
                    near.clone()
                };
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

fn soft01(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn basin_noise(p: Vec2) -> f32 {
    let grid = p.floor();
    let x = grid.x as i32;
    let z = grid.y as i32;
    let t = p - grid;
    let hash = |x: i32, z: i32| {
        let mut h = (x as u32).wrapping_mul(0x9e3779b1) ^ (z as u32).rotate_left(16) ^ 0x61c88647;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7feb352d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846ca68b);
        ((h ^ (h >> 16)) & 0xffff) as f32 / 65_535.0
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    lerp(
        lerp(hash(x, z), hash(x + 1, z), soft01(t.x)),
        lerp(hash(x, z + 1), hash(x + 1, z + 1), soft01(t.x)),
        soft01(t.y),
    )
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
    fn rectangular_map_scales_the_bounds_not_the_heightmap_or_checker() {
        let mut land = Landscape::basin();
        let before = land.clone();
        land.size_m = 24.;
        land.depth_m = Some(16.);
        assert_eq!(land.footprint(), Vec2::new(24., 16.));
        assert_eq!(land.mesh().terrain_grid, [12., 8., 6., 4.]);
        assert_eq!(land.heights, before.heights);
        assert_eq!(land.surface, before.surface);
        assert_eq!(land.height(Vec2::ZERO), Some(0.));
        for p in [Vec2::new(12.01, 0.), Vec2::new(0., 8.01)] {
            assert_eq!(land.height(p), None);
            assert_eq!(land.ray_hit(vec3(p.x, 25., p.y), Vec3::NEG_Y), None);
        }
        let encoded = serde_json::to_string(&land).unwrap();
        assert_eq!(serde_json::from_str::<Landscape>(&encoded).unwrap(), land);
        let mut older = serde_json::to_value(&land).unwrap();
        older.as_object_mut().unwrap().remove("depth_m");
        let older: Landscape = serde_json::from_value(older).unwrap();
        assert_eq!(older.footprint(), Vec2::splat(24.));
    }

    #[test]
    fn sharp_cliff_is_on_the_perimeter_and_shared_by_render_lods_and_physics() {
        let mut land = Landscape::basin();
        land.size_m = 24.;
        land.depth_m = Some(16.);
        land.cliff_depth_m = Some(3.);
        assert!(land.valid());
        let (points, tris) = land.collision_mesh();
        assert_eq!(points.len(), SIDE * SIDE + 4 * CELLS);
        assert_eq!(tris.len(), 2 * CELLS * CELLS + 8 * CELLS);
        let wall_floor = land.cliff_floor().unwrap();
        for chunk_layout in COMPONENT_CHOICES {
            land.components = chunk_layout;
            let mesh = land.mesh();
            let mut vertical = 0;
            for chunk in &mesh.chunks {
                assert_eq!(chunk.near[0].0, chunk.far[0].0);
                for i in chunk.near[0].0.clone() {
                    let v = &mesh.vertices[i as usize * 6..][..6];
                    if v[4] == 0. {
                        assert!(v[0].abs() == 12. || v[2].abs() == 8.);
                        assert!(v[1] >= wall_floor);
                        vertical += 1;
                    }
                }
            }
            assert_eq!(vertical, 24 * CELLS);
        }
        let wall = tris[2 * CELLS * CELLS].map(|i| points[i as usize]);
        assert_eq!((wall[1] - wall[0]).cross(wall[2] - wall[0]).normalize(), Vec3::NEG_Z);
        assert_eq!(wall[2].y, wall_floor);
        land.cliff_depth_m = Some(f32::INFINITY);
        assert!(!land.valid());
    }
    #[test]
    fn sculpt_falloff_profiles_and_clay_change_the_actual_heightfield() {
        for profile in Falloff::ALL {
            assert_eq!(profile.weight(0.5,0.5),1.);
            assert_eq!(profile.weight(1.,0.5),0.);
            assert_eq!(profile.weight(0.99,0.),1.);
        }
        assert!(Falloff::Sphere.weight(0.75,0.5) > Falloff::Linear.weight(0.75,0.5));
        assert!(Falloff::Tip.weight(0.75,0.5) < Falloff::Linear.weight(0.75,0.5));
        let mut land = Landscape::default();
        let high = (SIDE / 2) * SIDE + SIDE / 2 + 1;
        land.heights[high] = 2.;
        let mut plain = land.clone();
        let profile = SculptProfile { falloff: Falloff::Smooth, feather: 0.5, clay: true };
        land.stamp(Brush::Raise, Vec2::ZERO, 6., 0.2, BASE, Some(profile));
        plain.stamp(Brush::Raise, Vec2::ZERO, 6., 0.2, BASE, Some(SculptProfile { clay:false, ..profile }));
        assert_eq!(land.heights[high],2.);
        assert!(plain.heights[high] > 2.);
        assert!(land.height(Vec2::ZERO).unwrap() > BASE);
    }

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
    fn basin_centers_at_zero_and_sized_brush_ray_and_geometry_agree() {
        let mut land = Landscape::basin();
        assert!(land.valid() && land.trees.is_empty());
        assert_eq!(land.height(Vec2::ZERO), Some(0.0));
        assert_eq!(land.point(0, 0).x, -48.);
        assert_eq!(land.point(CELLS, CELLS).z, 48.);
        assert!(land.heights.iter().copied().fold(0.0, f32::max) > 7.);
        for z in -18..=18 {
            for x in -18..=18 {
                let p = Vec2::new(x as f32, z as f32);
                if p.length() <= 18. {
                    assert!(land.height(p).unwrap().abs() <= 0.055, "staging floor at {p}");
                }
            }
        }
        land.size_m = 120.;
        let p = Vec2::new(38.5, -20.75);
        let before = land.height(p).unwrap();
        land.dab(Brush::Raise, p, 7., 2., 0.);
        let after = land.height(p).unwrap();
        assert!(after > before + 0.6);
        let hit = land.ray_hit(vec3(p.x, 19., p.y), Vec3::NEG_Y).unwrap();
        assert!((hit.y - after).abs() < 1e-5);
        assert_eq!(
            land.height(Vec2::new(60., 0.)),
            Some(land.point(CELLS, CELLS / 2).y)
        );
        assert_eq!(land.height(Vec2::new(60.01, 0.)), None);
        land.dab(Brush::PaintTrees, p, 8., 1., 0.);
        assert!(!land.trees.is_empty());
        let tree = land.tree_cell(land.trees[0]).0;
        land.size_m *= 2.;
        assert!(land.tree_cell(land.trees[0]).0.abs_diff_eq(tree * 2., 1e-5));
        let reopened: Landscape =
            serde_json::from_str(&serde_json::to_string(&land).unwrap()).unwrap();
        assert_eq!(reopened, land);
        land.components = 3;
        assert!(!land.valid());
        land.components = 4;
        land.size_m = 0.;
        assert!(!land.valid());
    }

    #[test]
    fn terrain_pattern_scale_is_independent_of_world_component_width() {
        let mut land = Landscape::basin();
        assert_eq!(land.component_size_m(), 24.);
        let stored_heights = land.heights.clone();
        land.set_component_size_m(12.);
        land.surface.checker_size_m = 0.35;
        land.surface.grid_step_m = 2.0;
        land.surface.light_srgb = [150, 130, 100];
        assert_eq!(land.heights, stored_heights);
        assert_eq!(land.size_m, 48.);
        assert_eq!(land.mesh().surface, land.surface);
        assert_eq!(land.mesh().terrain_grid, [24., 24., 12., 12.]);
        assert_eq!(land.height(Vec2::ZERO), Some(0.));
        let decoded: Landscape = serde_json::from_str(&serde_json::to_string(&land).unwrap()).unwrap();
        assert_eq!(decoded, land);
        land.surface.checker_size_m = 0.;
        assert!(!land.valid());
    }

    #[test]
    fn each_component_partition_keeps_crack_free_neighbor_edges() {
        let mut land = Landscape::basin();
        land.size_m = 73.5;
        for count in COMPONENT_CHOICES {
            land.components = count;
            let cells = land.tile_cells();
            let mesh = land.mesh();
            assert_eq!(mesh.chunks.len(), count * count);
            let has = |section: &Range<i32>, point: Vec3| {
                section
                    .clone()
                    .any(|i| mesh.vertices[i as usize * 6..i as usize * 6 + 3] == point.to_array())
            };
            for zt in 0..count {
                for xt in 0..count {
                    let tile = &mesh.chunks[zt * count + xt];
                    assert_eq!(tile.near[0].0.len(), cells * cells * 6);
                    assert_eq!(tile.far[0], tile.near[0]);
                    for n in 0..=cells {
                        if xt + 1 < count {
                            let p = land.point((xt + 1) * cells, zt * cells + n);
                            assert!(
                                has(&tile.far[0].0, p)
                                    && has(&mesh.chunks[zt * count + xt + 1].near[0].0, p)
                            );
                        }
                        if zt + 1 < count {
                            let p = land.point(xt * cells + n, (zt + 1) * cells);
                            assert!(
                                has(&tile.far[0].0, p)
                                    && has(&mesh.chunks[(zt + 1) * count + xt].near[0].0, p)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn proxies_reduce_only_foliage_and_keep_identical_terrain() {
        let mut land = Landscape::basin();
        land.trees = vec![0];
        let mesh = land.mesh();
        assert_eq!(mesh.chunks.len(), TILE_COUNT * TILE_COUNT);
        let tile = &mesh.chunks[0];
        let tile_cells = land.tile_cells();
        assert_eq!(tile.near[0].0.len(), tile_cells * tile_cells * 6);
        assert_eq!(tile.far[0], tile.near[0]);
        let has = |sections: &[(Range<i32>, [u8; 3]); 3], point: Vec3| {
            sections[0]
                .0
                .clone()
                .any(|i| mesh.vertices[i as usize * 6..i as usize * 6 + 3] == point.to_array())
        };
        for z in 0..=tile_cells {
            let point = land.point(tile_cells, z);
            assert!(has(&mesh.chunks[0].far, point) && has(&mesh.chunks[1].near, point));
        }
        assert!(tile.near[1].0.len() > tile.far[1].0.len());
        assert!(tile.near[2].0.len() > tile.far[2].0.len());
        assert_eq!(tile.sections(tile.center, 25.)[0], tile.near[0]);
        assert_eq!(
            tile.sections(tile.center + Vec3::X * 100., 25.)[0],
            tile.far[0]
        );
    }
}

//! Static, metre-based landscape for the whole of Still Water.
use super::Blockout;
use crate::{environment::ExposedSurface, map_scene::WORLD_SCALE, player, training::Preview};
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use serde::Deserialize;
use shadow_formats::TerrainGrid;

pub(super) mod finishes;
use finishes::{Finish, Finishes};
pub(super) mod birds;
mod canopy;
mod footing;
pub(super) mod freight;
pub(super) use footing::{Footing, Ground};
mod forecourt;
pub(super) mod glass;
pub(super) mod grass;
mod houses;
mod landing;
mod parking;
mod reflection;
pub(super) mod relief;
mod roads;
mod scenery;
mod shore;
mod storefronts;
pub(super) use scenery::{Glazing, OutdoorLamp, window_lights};
mod van;
pub(super) mod water;
pub(super) mod woodland;
mod yards;

pub(super) const OFFSET: f32 = 1500.;
const SIZE: f32 = 4000.;
const CELLS: usize = 50;
const BUCKETS: usize = 250;
const SECTOR: f32 = 200.;
const ACROSS: usize = 20;
const PLAN: &str = include_str!("../../../../../assets/m01/landscape.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    seed: u32,
    roads: Vec<Road>,
    buildings: Vec<(Kind, f32, f32)>,
    frontages: Vec<yards::Frontage>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Surface {
    Asphalt,
    Gravel,
    Trail,
}

impl Surface {
    fn width(self) -> f32 {
        match self {
            Self::Asphalt => 5.8,
            Self::Gravel => 3.8,
            Self::Trail => 1.7,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Road {
    surface: Surface,
    // First point of each block with a retained stone carriageway.
    #[serde(default)]
    stone_blocks: Vec<usize>,
    points: Vec<Vec2>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    LakeHouse,
    Cottage,
    Boathouse,
    Shed,
    Inn,
    Garage,
    Workshop,
    Clinic,
    Shop,
    Bakery,
    FillingStation,
    Church,
    Stop,
}

impl Kind {
    fn dimensions(self) -> Vec3 {
        match self {
            Self::LakeHouse => Vec3::new(11., 5.8, 8.),
            Self::Cottage => Vec3::new(10., 4.8, 7.5),
            Self::Boathouse => Vec3::new(7., 3., 5.),
            Self::Shed => Vec3::new(5., 2.5, 4.),
            Self::Inn => Vec3::new(14., 6., 8.),
            Self::Garage | Self::Workshop => Vec3::new(13., 4.2, 8.),
            Self::Clinic => Vec3::new(12., 4., 7.),
            Self::Shop => Vec3::new(12., 5.74, 7.),
            Self::Bakery => Vec3::new(9.8, 5.85, 7.),
            Self::FillingStation => Vec3::new(9.6, 3.45, 5.6),
            Self::Church => Vec3::new(14., 7., 8.),
            Self::Stop => Vec3::new(3.5, 2.35, 1.5),
        }
    }
}

struct Building {
    kind: Kind,
    facade: Option<houses::Facade>,
    base: Vec3,
    size: Vec3,
}
struct Tree {
    foot: Vec3,
    height: f32,
    form: u32,
    variety: usize,
}

pub(super) struct Landscape {
    water: f32,
    roads: Vec<Road>,
    buildings: Vec<Building>,
    yards: Vec<yards::Yard>,
    parking: Vec<parking::Bay>,
    woods: Vec<Vec<Tree>>,
    obstacles: Vec<Vec<Rect>>,
}

fn ground(grid: &TerrainGrid, point: Vec2) -> Vec3 {
    let pos = Vec3::new(point.x, 0., -point.y);
    pos.with_y(player::surface(grid, pos).expect("validated landscape point"))
}

fn hash(mut seed: u32) -> u32 {
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb352d);
    seed ^= seed >> 15;
    seed = seed.wrapping_mul(0x846ca68b);
    seed ^ (seed >> 16)
}
pub(super) fn unit(seed: u32) -> f32 {
    (hash(seed) >> 8) as f32 / 16_777_216.
}

fn bucket(p: Vec2) -> UVec2 {
    (p * (BUCKETS as f32 / SIZE))
        .as_uvec2()
        .min(UVec2::splat(BUCKETS as u32 - 1))
}

impl Landscape {
    pub(super) fn prepare(
        grid: &mut TerrainGrid,
        water: f32,
        access: &[Vec2],
    ) -> Result<Self, &'static str> {
        let plan: Plan = serde_json::from_str(PLAN).map_err(|_| "invalid landscape plan")?;
        if grid.config.width != 1000 || grid.config.height != 1000 || grid.config.edge != 400. {
            return Err("Still Water needs a 4 km grid at four-metre spacing");
        }
        let mut result = Self {
            water,
            roads: plan.roads,
            buildings: Vec::new(),
            yards: Vec::new(),
            parking: Vec::new(),
            woods: (0..ACROSS * ACROSS).map(|_| Vec::new()).collect(),
            obstacles: vec![Vec::new(); BUCKETS * BUCKETS],
        };
        for (kind, x, north) in plan.buildings {
            let point = Vec2::new(x, north);
            if point.min_element() < 20. || point.max_element() > SIZE - 20. {
                return Err("building outside Still Water");
            }
            let mut base = ground(grid, point);
            // On the steep bank, cut or fill the pad to meet the approach.
            // This changes the shared ground, including collision and picks.
            let frontage = plan.frontages.iter().find(|f| f.site == point);
            let facade = frontage.and_then(|f| f.facade);
            if (kind == Kind::Cottage) != facade.is_some() {
                return Err("each Waldbrück cottage needs a facade");
            }
            let terrace = frontage.and_then(|f| f.terrace_height);
            if let Some(height) = terrace {
                if (height - base.y).abs() > 8. {
                    return Err("excessive Waldbrück terrace height change");
                }
                base.y = height;
            }
            let shoulder = if terrace.is_some() { 3.5 } else { 2. };
            let mut size = kind.dimensions();
            if let Some(facade) = facade {
                size.y = facade.height();
            }
            if base.y <= water || result.blocked(base, base) {
                return Err("invalid Still Water building site");
            }
            let half = size.xz() / 2.;
            result.add_bounds(point, half);
            // Terraces cut into the slope, with a soft shoulder outside the walls.
            let middle = (point / 4.).as_ivec2();
            for j in middle.y - 5..=middle.y + 5 {
                for i in middle.x - 5..=middle.x + 5 {
                    let p = Vec2::new(i as f32, j as f32) * 4.;
                    let gap = ((point - p).abs() - half).max(Vec2::ZERO).length();
                    let z = &mut grid.heights[j as usize * 1000 + i as usize];
                    if *z * WORLD_SCALE > water {
                        *z = z.lerp(
                            base.y / WORLD_SCALE,
                            1. - crate::environment::smooth(shoulder, shoulder + 7., gap),
                        );
                    }
                }
            }
            result.buildings.push(Building {
                kind,
                facade,
                base,
                size,
            });
        }
        result.roads.push(Road {
            surface: Surface::Gravel,
            stone_blocks: vec![],
            points: access.to_vec(),
        });
        for road in &result.roads {
            if road.points.len() < 2
                || road.stone_blocks.iter().any(|&i| {
                    !matches!(road.surface, Surface::Asphalt) || i >= road.points.len() - 1
                })
                || road
                    .points
                    .iter()
                    .any(|p| p.min_element() < 0. || p.max_element() > SIZE)
                || road
                    .points
                    .windows(2)
                    .any(|pair| pair[0].distance(pair[1]) < 1.)
            {
                return Err("invalid Still Water road");
            }
        }
        forecourt::prepare(&mut result, grid)?;
        scenery::reserve_yard(&mut result);
        yards::prepare(&mut result, plan.frontages)?;
        parking::prepare(&mut result, grid)?;
        result.plant(grid, plan.seed);
        Ok(result)
    }

    fn add_bounds(&mut self, point: Vec2, half: Vec2) {
        let rect = Rect::from_center_half_size(point, half + Vec2::splat(0.2));
        let a = bucket(rect.min);
        let b = bucket(rect.max);
        for y in a.y..=b.y {
            for x in a.x..=b.x {
                self.obstacles[y as usize * BUCKETS + x as usize].push(rect);
            }
        }
    }
    pub(super) fn blocked(&self, from: Vec3, to: Vec3) -> bool {
        // Order checks break the path into sub-metre steps. Also sweep longer
        // displacements for direct movement and followers.
        let p = Vec2::new(from.x, -from.z);
        let q = Vec2::new(to.x, -to.z);
        let a = bucket(p.min(q));
        let b = bucket(p.max(q));
        for y in a.y..=b.y {
            for x in a.x..=b.x {
                for r in &self.obstacles[y as usize * BUCKETS + x as usize] {
                    if r.contains(q) {
                        return true;
                    }
                    if p == q || r.contains(p) {
                        continue;
                    }
                    let mut low = 0.0f32;
                    let mut high = 1.0f32;
                    for axis in 0..2 {
                        let d = q[axis] - p[axis];
                        if d == 0. {
                            if p[axis] < r.min[axis] || p[axis] > r.max[axis] {
                                high = -1.;
                            }
                        } else {
                            let u = (r.min[axis] - p[axis]) / d;
                            let v = (r.max[axis] - p[axis]) / d;
                            low = low.max(u.min(v));
                            high = high.min(u.max(v));
                        }
                    }
                    if low <= high {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "terrain_tiles": ACROSS*ACROSS,
            "tile_metres": SECTOR,
            "core_offset_metres":[OFFSET,OFFSET],
            "buildings": self.buildings.len(),
            "homes": self.buildings.iter().filter(|b|matches!(b.kind,Kind::Cottage|Kind::LakeHouse)).count(),
            "street_entrances": self.yards.len(),
            "parked_cars": self.parking.len(),
            "residential_yards": self.yards.iter().filter(|y|y.enclosed()).count(),
            "trees": self.woods.iter().map(Vec::len).sum::<usize>(),
            "road_metres": self.roads.iter().flat_map(|r|r.points.windows(2)).map(|p|p[0].distance(p[1])).sum::<f32>()
        })
    }

    pub(super) fn ground_colors(&self, grid: &TerrainGrid) -> Vec<u8> {
        let mut pixels = Vec::with_capacity(grid.heights.len() * 4);
        let w = grid.config.width;
        // Scatter organic ground tint onto the survey lattice, once at load.
        let mut litter = vec![0.0f32; grid.heights.len()];
        for tree in self.woods.iter().flatten() {
            let p = Vec2::new(tree.foot.x, -tree.foot.z) / (grid.config.edge * WORLD_SCALE);
            let cell = p.floor().as_uvec2();
            let radius = tree.height * 0.065 + 0.48;
            for row in cell.y.saturating_sub(1)..=(cell.y + 2).min(grid.config.height as u32 - 1) {
                for col in cell.x.saturating_sub(1)..=(cell.x + 2).min(w as u32 - 1) {
                    let weight = 1.
                        - p.distance_squared(Vec2::new(col as f32, row as f32)) / (radius * radius);
                    let value = &mut litter[row as usize * w + col as usize];
                    *value = value.max(weight);
                }
            }
        }
        for (i, z) in grid.heights.iter().copied().enumerate() {
            let (x, y) = (i % w, i / w);
            let slope = ((z - grid.sample(x + 1, y)).abs() + (z - grid.sample(x, y + 1)).abs())
                * WORLD_SCALE
                / 4.;
            let h = z * WORLD_SCALE;
            let variation = unit(i as u32) * 0.20 + unit(((x / 6) + w * (y / 6)) as u32) * 0.10;
            let grass = Vec3::new(92., 111., 63.).lerp(
                Vec3::new(67., 89., 52.),
                crate::environment::smooth(18., 65., h),
            );
            let rock = grass.lerp(
                Vec3::new(134., 126., 108.),
                crate::environment::smooth(0.28, 0.78, slope),
            );
            let tint = Vec3::new(158., 133., 91.).lerp(
                rock,
                crate::environment::smooth(self.water + 0.3, self.water + 1.55, h),
            ) * (0.86 + variation);
            // Broad moist greens break up the dry straw swatch around the HQ.
            let meadow = ((h - self.water - 0.24) * 1.7).clamp(0., 1.);
            let patch = 0.5
                + 0.25 * (x as f32 * 1.07 + y as f32 * 0.47).sin()
                + 0.25 * (x as f32 * 0.51 - y as f32 * 1.63).cos();
            let tint = tint.lerp(
                tint * Vec3::new(0.65, 0.84, 0.66),
                meadow * (0.32 + patch * 0.68),
            );
            let tint = tint.lerp(Vec3::new(70., 60., 38.), litter[i] * 0.8);
            pixels.extend([tint.x as u8, tint.y as u8, tint.z as u8, 255]);
        }
        pixels
    }
}

// Match the same smooth shading on terrain, clipped roads and shoulders.
fn ground_normal(grid: &TerrainGrid, x: usize, y: usize) -> Vec3 {
    let dx = grid.sample(x.saturating_sub(1), y) - grid.sample(x + 1, y);
    let dz = grid.sample(x, y + 1) - grid.sample(x, y.saturating_sub(1));
    Vec3::new(dx, grid.config.edge * 2., dz).normalize()
}

// Use global neighbours for normals on both sides of each tile seam.
pub(super) fn terrain_tiles(grid: &TerrainGrid, tint: &[u8]) -> Vec<Mesh> {
    let edge = grid.config.edge;
    let mut indices = Vec::with_capacity(6 * CELLS * CELLS);
    for y in 0..CELLS {
        for x in 0..CELLS {
            let a = (y * (CELLS + 1) + x) as u32;
            let b = a + CELLS as u32 + 1;
            indices.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
    }
    let mut tiles = Vec::new();
    for row in 0..ACROSS {
        for col in 0..ACROSS {
            let count = (CELLS + 1).pow(2);
            let mut positions = Vec::with_capacity(count);
            let mut normals = Vec::with_capacity(count);
            let mut uv = Vec::with_capacity(count);
            let mut colors = Vec::with_capacity(count);
            for y in row * CELLS..=(row + 1) * CELLS {
                for x in col * CELLS..=(col + 1) * CELLS {
                    positions.push([x as f32 * edge, grid.sample(x, y), -(y as f32) * edge]);
                    normals.push(ground_normal(grid, x, y).to_array());
                    // Continuous UVs in metres across all 400 sectors. Preserve
                    // altitude, bank and slope tints at the survey vertices.
                    let p = Vec2::new(x as f32, y as f32) * edge * WORLD_SCALE;
                    let offset = Vec2::new((p.y * 0.21).sin(), (p.x * 0.26).cos()) * 0.38;
                    uv.push(((p + offset) / 4.7).to_array());
                    let i = (y.min(grid.config.height - 1) * grid.config.width
                        + x.min(grid.config.width - 1))
                        * 4;
                    let color = Vec3::new(tint[i] as f32, tint[i + 1] as f32, tint[i + 2] as f32)
                        / Vec3::new(119., 110., 79.);
                    colors.push((color * color).extend(1.).to_array());
                }
            }
            tiles.push(
                Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::RENDER_WORLD,
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
                .with_inserted_indices(Indices::U32(indices.clone())),
            );
        }
    }
    tiles
}

#[derive(Default)]
pub(super) struct Batch {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

pub(super) fn rgb(value: u32) -> Vec3 {
    let c = Vec3::new(
        (value >> 16) as f32,
        ((value >> 8) & 255) as f32,
        (value & 255) as f32,
    ) / 255.;
    c * c
}

impl Batch {
    pub(super) fn face<const N: usize>(&mut self, vertices: [Vec3; N], color: Vec3) {
        let n = (vertices[1] - vertices[0])
            .cross(vertices[2] - vertices[0])
            .normalize_or(Vec3::Y);
        let start = self.positions.len() as u32;
        self.positions.extend(vertices.map(|p| p.to_array()));
        self.colors.extend([color.extend(1.).to_array(); N]);
        self.normals.extend([n.to_array(); N]);
        for i in 2..N as u32 {
            self.indices.extend([start, start + i - 1, start + i]);
        }
    }
    pub(super) fn solid(&mut self, centre: Vec3, size: Vec3, color: Vec3) {
        let [x, y, z] = [
            Vec3::X * size.x * 0.5,
            Vec3::Y * size.y * 0.5,
            Vec3::Z * size.z * 0.5,
        ];
        for (n, a, b) in [(x, y, z), (y, z, x), (z, x, y)] {
            for sign in [-1., 1.] {
                let o = centre + n * sign;
                let a = a * sign;
                self.face([o - a - b, o + a - b, o + a + b, o - a + b], color);
            }
        }
    }
    pub(super) fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

pub(super) fn spawn(
    mut commands: Commands,
    site: Res<Blockout>,
    preview: Res<Preview>,
    roof: Single<Entity, With<super::blockout::Roof>>,
    finishes: Option<Res<Finishes>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(world) = &site.landscape else { return };
    let Some(grid) = &preview.grid else { return };
    let finishes = finishes.expect("bundled M01 finishes");
    scenery::headquarters(
        &site,
        *roof,
        &mut commands,
        &mut meshes,
        &mut materials,
        &finishes,
    );
    scenery::spawn(
        world,
        grid,
        &mut commands,
        &mut meshes,
        &mut materials,
        &finishes,
    );
    canopy::understory(
        &site,
        world,
        grid,
        &mut commands,
        &mut meshes,
        &finishes.leaves,
    );
    woodland::spawn(world, &mut commands, &mut meshes, &finishes);
    birds::spawn(world, grid, &mut commands, &mut meshes, &mut materials);
}

#[cfg(test)]
mod tests {
    use super::super::{BUNDLED_TERRAIN, WORLD_TERRAIN, decode};
    use super::*;

    #[test]
    fn survey_seams_and_picks_match_the_playable_surface() {
        let (grid, _) = decode(WORLD_TERRAIN).unwrap();
        let (core, _) = decode(BUNDLED_TERRAIN).unwrap();
        assert_eq!(grid.extent().map(|v| v * WORLD_SCALE), [4000., 4000.]);
        for y in 12..238 {
            for x in 12..238 {
                assert_eq!(core.sample(x, y), grid.sample(x + 375, y + 375));
            }
        }
        let tint: Vec<u8> = (0..grid.heights.len())
            .flat_map(|i| [i as u8, (i / 256) as u8, 79, 255])
            .collect();
        let tiles = terrain_tiles(&grid, &tint);
        assert_eq!(tiles.len(), 400);
        let side = CELLS + 1;
        let field = |i: usize, attr| tiles[i].attribute(attr).unwrap().get_bytes();
        for i in 0..tiles.len() {
            assert_eq!(tiles[i].indices().unwrap().len(), CELLS * CELLS * 6);
            for (attribute, size) in [
                (Mesh::ATTRIBUTE_POSITION, 12),
                (Mesh::ATTRIBUTE_NORMAL, 12),
                (Mesh::ATTRIBUTE_UV_0, 8),
                (Mesh::ATTRIBUTE_COLOR, 16),
            ] {
                let v = field(i, attribute);
                assert_eq!(v.len(), side * side * size);
                if i % ACROSS != ACROSS - 1 {
                    let right = field(i + 1, attribute);
                    for j in 0..side {
                        let a = (j * side + CELLS) * size;
                        let b = j * side * size;
                        assert_eq!(&v[a..a + size], &right[b..b + size]);
                    }
                }
                if i + ACROSS < tiles.len() {
                    assert_eq!(
                        &v[CELLS * side * size..],
                        &field(i + ACROSS, attribute)[..side * size]
                    );
                }
            }
        }
        for (p, offset) in [
            (Vec2::new(0.5, 3999.6), Vec3::Y * 80.),
            (Vec2::new(3998.7, 0.3), Vec3::new(22., 128., -8.)),
            (Vec2::new(1789., 2380.), Vec3::Y * 12.),
            (Vec2::new(1251.9, 2015.8), Vec3::new(-22., 95., 0.)),
            (Vec2::new(2876.4, 3700.9), Vec3::new(5., 64., 43.)),
        ] {
            let target = ground(&grid, p);
            let hit =
                crate::orders::terrain_hit(&grid, target + offset, -offset.normalize()).unwrap();
            assert!(hit.distance(target) < 0.002, "{hit:?} vs {target:?}");
        }
    }

    #[test]
    fn roads_are_dry_and_clear_and_scenery_blocks_movement() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let trees = world.woods.iter().flatten().count();
        assert!((60_000..95_000).contains(&trees));
        let tree = world.woods.iter().flatten().next().unwrap();
        assert!(world.blocked(tree.foot - Vec3::X, tree.foot + Vec3::X));
        assert!(world.blocked(tree.foot, tree.foot));
        assert!(!world.blocked(tree.foot, tree.foot + Vec3::X));
        for i in 0..55 {
            let deck = scenery::plank(&grid, world.water, i);
            for x in [-1.2, 0., 1.2] {
                let foot = ground(&grid, Vec2::new(deck.x + x, -deck.z));
                assert!(foot.y < deck.y - 0.05, "pier buried at {foot:?}");
            }
        }
        for b in &world.buildings {
            assert!(world.blocked(b.base, b.base));
            assert!(b.base.y > world.water);
        }
        assert!(site.shelter_triangles().len() >= 6 + world.buildings.len() * 4);
        let roads = roads::build(world, &grid, &mut Batch::default());
        for surface in [&roads.asphalt, &roads.setts, &roads.slabs] {
            surface.check_mapping();
        }
        let verges = &roads.verge;
        assert!(verges.colors.iter().all(|c| (0. ..=1.).contains(&c[3])));
        assert!(verges.colors.iter().any(|c| c[3] < 0.01));
        assert!(verges.colors.iter().any(|c| c[3] > 0.99));
        for strips in [
            &roads.track,
            verges,
            &roads.asphalt.mesh,
            &roads.setts.mesh,
            &roads.slabs.mesh,
        ] {
            assert!(!strips.positions.is_empty());
            for triangle in strips.indices.as_chunks::<3>().0 {
                let vertices = triangle.map(|i| Vec3::from_array(strips.positions[i as usize]));
                let point = vertices.into_iter().sum::<Vec3>() / 3.;
                let lift = point.y - player::surface(&grid, point).unwrap();
                assert!(
                    (0.013..0.06).contains(&lift),
                    "road deviates from terrain by {lift} at {point:?}"
                );
            }
        }
        for road in &world.roads {
            for pair in road.points.windows(2) {
                let steps = pair[0].distance(pair[1]).ceil() as usize;
                let mut last = ground(&grid, pair[0]);
                for j in 0..=steps {
                    let p = ground(&grid, pair[0].lerp(pair[1], j as f32 / steps as f32));
                    assert!(p.y > world.water, "submerged road at {p:?}");
                    assert!(!world.blocked(last, p), "obstruction at {p:?}");
                    last = p;
                }
            }
        }
    }
}

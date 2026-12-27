//! Drape the lane and shoulders on the same triangles as foot placement.
use super::*;

fn clip(input: &[Vec2], normal: Vec2, limit: f32) -> Vec<Vec2> {
    let Some(mut last) = input.last().copied() else {
        return Vec::new();
    };
    let mut prev = normal.dot(last) - limit;
    let mut output = Vec::with_capacity(input.len() + 1);
    for &next in input {
        let value = normal.dot(next) - limit;
        if (prev < 0. && value > 0.) || (prev > 0. && value < 0.) {
            output.push(last.lerp(next, prev / (prev - value)));
        }
        if value >= 0. {
            output.push(next);
        }
        last = next;
        prev = value;
    }
    output
}

// Use the terrain diagonal also for clipped road vertices. Flat face
// normals used to reveal every grid edge in wet gravel at dawn.
fn normal_at(grid: &TerrainGrid, point: Vec2) -> [f32; 3] {
    let cell = point / (grid.config.edge * WORLD_SCALE);
    let [x, y] = cell.as_uvec2().to_array().map(|v| v as usize);
    let [u, v] = cell.fract().to_array();
    let a = ground_normal(grid, x, y);
    let c = ground_normal(grid, x + 1, y + 1);
    let n = if u >= v {
        a * (1. - u) + ground_normal(grid, x + 1, y) * (u - v) + c * v
    } else {
        a * (1. - v) + ground_normal(grid, x, y + 1) * (v - u) + c * u
    };
    n.normalize().to_array()
}

pub(super) fn project(
    batch: &mut Batch,
    grid: &TerrainGrid,
    corners: [Vec2; 4],
    color: Vec3,
    lift: f32,
) {
    let low = (corners.into_iter().fold(Vec2::splat(SIZE), Vec2::min) / 4.).as_uvec2();
    let high = (corners.into_iter().fold(Vec2::ZERO, Vec2::max) / 4.).as_uvec2();
    for y in low.y..=high.y {
        for x in low.x..=high.x {
            let origin = Vec2::new(x as f32, y as f32) * 4.;
            let local = corners.map(|p| p - origin);
            let row = clip(&clip(&local, Vec2::X, 0.), -Vec2::X, -4.);
            let cell = clip(&clip(&row, Vec2::Y, 0.), -Vec2::Y, -4.);
            for normal in [Vec2::new(1., -1.), Vec2::new(-1., 1.)] {
                let polygon = clip(&cell, normal, 0.);
                for i in 2..polygon.len() {
                    let mut points = [polygon[0], polygon[i - 1], polygon[i]];
                    let area = (points[1] - points[0]).perp_dot(points[2] - points[0]);
                    if area.abs() < 1e-6 {
                        continue;
                    }
                    // Both sidewalks face up. With reversed winding the two-sided
                    // material would flip the interpolated normals on one bank.
                    if area < 0. {
                        points.swap(1, 2);
                    }
                    let first = batch.positions.len();
                    batch.face(
                        points.map(|p| ground(grid, origin + p) + Vec3::Y * lift),
                        color,
                    );
                    batch.normals[first..]
                        .copy_from_slice(&points.map(|p| normal_at(grid, origin + p)));
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Band {
    Lane,
    Shoulder,
    Setts(Vec2, f32),
    Slabs(Vec2),
}

fn distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    let t = ((p - a).dot(v) / v.length_squared().max(0.000001)).clamp(0., 1.);
    p.distance(a + v * t)
}

// Shoulder quads enter in inside-to-outside order. Evaluate the fade
// after terrain clipping, including vertices introduced at tile edges.
fn feather(verge: &mut Batch, grid: &TerrainGrid, corners: [Vec2; 4], color: Vec3, lift: f32) {
    let start = verge.positions.len();
    project(verge, grid, corners, color, lift);
    let [a, b, c, d] = corners;
    for (point, tint) in verge.positions[start..]
        .iter()
        .zip(&mut verge.colors[start..])
    {
        let p = Vec2::new(point[0], -point[2]);
        let inner = distance(p, a, b);
        let outer = distance(p, c, d);
        tint[3] = outer / (inner + outer).max(0.000001);
    }
}

// Keep paving joints aligned with each street through terrain clipping.
// Projecting in map space also keeps the pattern continuous between quads.
#[derive(Default)]
pub(super) struct Paving {
    pub(super) mesh: Batch,
    uv: Vec<[f32; 2]>,
    tangents: Vec<[f32; 4]>,
}

impl Paving {
    #[cfg(test)]
    pub(super) fn check_mapping(&self) {
        assert_eq!(self.mesh.positions.len(), self.uv.len());
        assert_eq!(self.uv.len(), self.tangents.len());
        for (i, t) in self.tangents.iter().enumerate() {
            assert!(Vec2::from_array(self.uv[i]).is_finite());
            let u = Vec4::from_array(*t).truncate();
            assert!(
                u.is_normalized() && u.dot(Vec3::from_array(self.mesh.normals[i])).abs() < 0.0001
            );
        }
    }

    pub(super) fn finish(self) -> Mesh {
        self.mesh
            .finish()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
    }
}

#[derive(Default)]
pub(super) struct Roads {
    pub(super) track: Batch,
    pub(super) verge: Batch,
    pub(super) asphalt: Paving,
    pub(super) setts: Paving,
    pub(super) slabs: Paving,
}

impl Roads {
    pub(super) fn lay(
        &mut self,
        grid: &TerrainGrid,
        material: Ground,
        corners: [Vec2; 4],
        color: Vec3,
        lift: f32,
        band: Band,
    ) {
        let (surface, along, repeat) = match band {
            Band::Shoulder => return feather(&mut self.verge, grid, corners, color, lift),
            Band::Setts(axis, size) => (&mut self.setts, axis, size),
            Band::Slabs(axis) => (&mut self.slabs, axis, 2.8),
            Band::Lane if material == Ground::Asphalt => (&mut self.asphalt, Vec2::X, 1.49),
            Band::Lane => {
                let strip = &mut self.track;
                let start = strip.positions.len();
                project(strip, grid, corners, color, lift);
                for (point, tint) in strip.positions[start..]
                    .iter()
                    .zip(&mut strip.colors[start..])
                {
                    let p = Vec2::new(point[0], -point[2]);
                    let f = 0.93
                        + 0.092 * (p.x * 0.79 + p.y * 0.43).sin()
                        + 0.07 * (p.y * 1.08 - p.x * 0.11).cos();
                    tint[..3].iter_mut().for_each(|c| *c *= f);
                }
                return;
            }
        };
        let start = surface.mesh.positions.len();
        project(&mut surface.mesh, grid, corners, color, lift);
        let axis = Vec3::new(along.x, 0., -along.y);
        for i in start..surface.mesh.positions.len() {
            let p = Vec3::from_array(surface.mesh.positions[i]);
            let n = Vec3::from_array(surface.mesh.normals[i]);
            let u = (axis - n * n.dot(axis)).normalize();
            surface
                .uv
                .push([p.dot(axis) / repeat, p.dot(axis.cross(Vec3::Y)) / repeat]);
            surface.tangents.push(u.extend(-1.).to_array());
            let f = 1.93
                + 0.14 * (p.x * 0.53 + p.z * 0.37).sin()
                + 0.09 * (p.z * 1.37 - p.x * 0.82).cos();
            surface.mesh.colors[i][..3].iter_mut().for_each(|c| *c *= f);
        }
    }
}

pub(super) fn build(world: &Landscape, grid: &TerrainGrid, posts: &mut Batch) -> Roads {
    let mut roads = Roads::default();
    let mut lay =
        |ground, corners, color, lift, band| roads.lay(grid, ground, corners, color, lift, band);
    visit(world, Some((grid, posts)), &mut lay);
    parking::paving(world, &mut lay);
    forecourt::paving(world, &mut lay);
    repairs(world, grid, &mut roads);
    roads
}

// Worn margins, irregular asphalt repairs and iron drain covers. All lifts
// are under 6 cm. The thin overlays keep the underlying footstep type.
fn repairs(world: &Landscape, grid: &TerrainGrid, roads: &mut Roads) {
    for road in world
        .roads
        .iter()
        .filter(|r| matches!(r.surface, Surface::Asphalt))
    {
        for (i, pair) in road.points.windows(2).enumerate() {
            if road.stone_blocks.contains(&i) {
                continue;
            }
            let dir = (pair[1] - pair[0]).normalize();
            let side = dir.perp();
            let distance = pair[0].distance(pair[1]);
            for k in 0..(distance / 12.) as u32 {
                let seed = hash(i as u32 * 129 + k);
                let at = pair[0]
                    + dir * (5. + k as f32 * 12. + unit(seed) * 2.)
                    + side * (unit(seed ^ 5) * 2.86 - 1.43);
                let axis = dir * (0.59 + unit(seed ^ 63) * 1.62);
                let across = side * (0.18 + unit(seed ^ 14) * 0.47);
                let point = |x, y| at + axis * x + across * y;
                let shade = rgb(0x4f4d4d) * (0.76 + unit(seed ^ 18) * 0.69);
                let mut a = point(-1., -0.54);
                let mut b = point(-1., 0.68);
                for j in 1..=5 {
                    let x = -1. + 0.4 * j as f32;
                    let u = point(x, -0.68 - unit(seed ^ j) * 0.42);
                    let v = point(x, 0.69 + unit(seed ^ (j * 71)) * 0.4);
                    roads.lay(
                        grid,
                        Ground::Asphalt,
                        [a, u, v, b],
                        shade,
                        0.052,
                        Band::Lane,
                    );
                    a = u;
                    b = v;
                }
            }
        }
    }
    for p in [
        Vec2::new(2128., 2210.),
        Vec2::new(2145., 2213.8),
        Vec2::new(2162., 2210.5),
    ] {
        for i in 0..16 {
            let ring = |j: u32| Vec2::from_angle(j as f32 * std::f32::consts::FRAC_PI_8);
            let (a, b) = (ring(i), ring(i + 1));
            for (r, t, tint) in [
                (0.0, 0.30, 0x4b4640),
                (0.30, 0.327, 0x292826),
                (0.327, 0.36, 0x6a655d),
            ] {
                roads.lay(
                    grid,
                    Ground::Asphalt,
                    [p + a * r, p + a * t, p + b * t, p + b * r],
                    rgb(tint),
                    0.056,
                    Band::Lane,
                );
            }
        }
    }
}

// R120: a retained strip of rounded stones between two more even runs.
// Cut all three bands from the same end sections so the bends stay closed.
fn stone_lanes(
    [a, b, c, d]: [Vec2; 4],
    axis: Vec2,
    lift: f32,
    mut patch: impl FnMut(Ground, [Vec2; 4], Vec3, f32, Band),
) {
    let mut left = [a, b];
    for (t, shade, scale) in [
        (0.06, 0x69635c, 2.1),
        (0.39, 0x96928b, 2.85),
        (0.61, 0x79736e, 2.05),
        (0.94, 0x96928b, 2.85),
        (1., 0x69635c, 2.1),
    ] {
        let right = [a.lerp(d, t), b.lerp(c, t)];
        patch(
            Ground::Stone,
            [left[0], left[1], right[1], right[0]],
            rgb(shade),
            lift,
            Band::Setts(axis, scale),
        );
        left = right;
    }
}

// Both the player surface lookup and the draped road mesh use these
// clipped lane and shoulder outlines, including joins on curved roads.
pub(super) fn visit(
    world: &Landscape,
    mut markers: Option<(&TerrainGrid, &mut Batch)>,
    mut patch: impl FnMut(Ground, [Vec2; 4], Vec3, f32, Band),
) {
    for (index, road) in world.roads.iter().enumerate() {
        let (color, layer) = match road.surface {
            Surface::Asphalt => (0x585758, 0.046),
            Surface::Gravel => (0x87765d, 0.03),
            Surface::Trail => (0x826b4b, 0.015),
        };
        let lift = layer + index as f32 * 0.001;
        let half = road.surface.width() * 0.5;
        let normal = |i: usize| {
            (road.points[(i + 1).min(road.points.len() - 1)] - road.points[i.saturating_sub(1)])
                .normalize()
                .perp()
        };
        let mut prev: Option<[Vec2; 4]> = None;
        for (i, pair) in road.points.windows(2).enumerate() {
            let count = (pair[0].distance(pair[1]) / 4.).ceil() as usize;
            for j in usize::from(i > 0)..=count {
                let t = j as f32 / count as f32;
                let p = pair[0].lerp(pair[1], t);
                let side = normal(i).lerp(normal(i + 1), t).normalize_or_zero();
                let row = [-half - 0.27, -half, half, half + 0.27]
                    .map(|offset| (p + side * offset).clamp(Vec2::ZERO, Vec2::splat(SIZE)));
                if let Some(last) = prev {
                    for k in 0..3 {
                        if k == 1 && road.stone_blocks.contains(&i) {
                            stone_lanes(
                                [last[1], row[1], row[2], last[2]],
                                (pair[1] - pair[0]).normalize(),
                                lift,
                                &mut patch,
                            );
                            continue;
                        }
                        let ground = match (k, road.surface) {
                            (1, Surface::Asphalt) => Ground::Asphalt,
                            (1, Surface::Trail) => Ground::Trail,
                            _ => Ground::Gravel,
                        };
                        patch(
                            ground,
                            if k == 0 {
                                [row[1], last[1], last[0], row[0]]
                            } else {
                                [last[k], row[k], row[k + 1], last[k + 1]]
                            },
                            if k == 1 { rgb(color) } else { rgb(0x88785c) },
                            lift,
                            if k == 1 { Band::Lane } else { Band::Shoulder },
                        );
                    }
                }
                if let Some((grid, posts)) = &mut markers
                    && matches!(road.surface, Surface::Asphalt)
                    && j % 8 == 3
                    && !(2050. ..2240.).contains(&p.x)
                    && forecourt::sites(world).all(|b| (p.x - b.base.x).abs() > 16.)
                    && world.yards.iter().all(|yard| yard.path[2].distance(p) > 5.)
                    && world.parking.iter().all(|bay| bay.centre.distance(p) > 7.)
                {
                    for location in [ground(grid, row[0]), ground(grid, row[3])] {
                        posts.solid(
                            location + Vec3::Y * 0.42,
                            Vec3::new(0.13, 0.98, 0.13),
                            rgb(0xeee8d3),
                        );
                        posts.solid(
                            location + Vec3::Y * 0.72,
                            Vec3::new(0.14, 0.21, 0.14),
                            rgb(0x312e29),
                        );
                    }
                }
                prev = Some(row);
            }
        }
    }
}

// Share the wear strips with ground cover. They do not alter footfalls.
const PATHS: [(Vec2, Vec2, f32); 8] = [
    (Vec2::new(1778., 2380.), Vec2::new(1782.5, 2380.), 0.95),
    (Vec2::new(1780.5, 2381.), Vec2::new(1779.5, 2384.6), 0.64),
    (Vec2::new(1779.5, 2384.6), Vec2::new(1774., 2386.2), 0.63),
    (Vec2::new(1774., 2386.2), Vec2::new(1762., 2385.6), 0.53),
    (Vec2::new(1762., 2385.6), Vec2::new(1760., 2388.), 0.57),
    (Vec2::new(1783., 2381.), Vec2::new(1784.1, 2385.), 0.67),
    (Vec2::new(1785.6, 2381.5), Vec2::new(1786., 2384.), 0.62),
    (Vec2::new(1788.9, 2382.), Vec2::new(1789.5, 2385.5), 0.46),
];
pub(super) fn trampled(p: Vec2) -> bool {
    (1755. ..1793.).contains(&p.x)
        && (2373. ..2390.).contains(&p.y)
        && (PATHS
            .iter()
            .any(|&(a, b, width)| distance(p, a, b) < width * 0.7)
            || (p - (scenery::VAN + Vec2::new(1., 0.45)))
                .abs()
                .cmplt(Vec2::new(3.25, 1.35))
                .all())
}

// The 20 subdivisions use the same diagonal as each 4 m ground cell.
pub(super) fn approach(batch: &mut Batch, grid: &TerrainGrid, van: Vec2) {
    use crate::environment::smooth;
    let contact =
        |p: Vec2, centre: Vec2, half: Vec2| ((p - centre).abs() - half).max(Vec2::ZERO).length();
    let mut last = Vec::new();
    for row in 0..=80 {
        let mut next = Vec::with_capacity(181);
        for col in 0..=180 {
            let p = Vec2::new(1756., 2374.) + Vec2::new(col as f32, row as f32) * 0.2;
            let random = unit(181 * row + col);
            let scatter = (random - 0.5) * 0.24 + (p.y * 4.1 + p.x * 1.3).sin() * 0.067;
            let mut strength = 0f32;
            for &(a, b, w) in &PATHS {
                let d = distance(p, a, b);
                strength = strength.max(0.66 * (1. - smooth(0.05, w + 0.23, d + scatter)));
            }
            let crate_dist = contact(p, Vec2::new(1782.5, 2385.), Vec2::new(0.82, 0.55));
            let van_dist = contact(p, van, Vec2::new(2.1, 0.94));
            let wear = 1. - smooth(0., 0.71, crate_dist.min(van_dist) + scatter);
            let mut track = 0f32;
            for side in [-1., 1.] {
                let a = van + Vec2::new(-2.2, 0.77 * side);
                let b = van + Vec2::new(2., 0.77 * side);
                let c = van + Vec2::new(4.3, 1.08 + 0.77 * side);
                let d = distance(p, a, b).min(distance(p, b, c));
                track = track.max(1. - smooth(0.08, 0.34, d + scatter * 0.27));
            }
            let density = strength.max(wear * 0.85).max(track * 0.96);
            let shade = 0.83 + 0.29 * random - 0.36 * wear;
            let color = rgb(0x89724f).lerp(rgb(0x514333), track) * shade;
            next.push((ground(grid, p) + Vec3::Y * 0.013, color.extend(density)));
        }
        if !last.is_empty() {
            for i in 1..next.len() {
                let patch: [(Vec3, Vec4); 4] = [last[i - 1], last[i], next[i], next[i - 1]];
                if patch.iter().all(|(_, color)| color.w < 0.001) {
                    continue;
                }
                let start = batch.colors.len();
                batch.face(patch.map(|v| v.0), Vec3::ONE);
                batch.normals[start..]
                    .copy_from_slice(&patch.map(|(p, _)| normal_at(grid, Vec2::new(p.x, -p.z))));
                batch.colors[start..].copy_from_slice(&patch.map(|v| v.1.to_array()));
            }
        }
        last = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    #[test]
    fn worn_approach_follows_the_same_ground_at_every_triangle() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let _site = Blockout::world(&mut grid).unwrap();
        let mut worn = Batch::default();
        approach(&mut worn, &grid, Vec2::new(1782.5, 2376.4));
        assert!(!worn.positions.is_empty());
        assert!(worn.colors.iter().all(|v| (0. ..=1.).contains(&v[3])));
        assert!(worn.colors.iter().any(|v| v[3] > 0.9));
        for (p, n) in worn.positions.iter().zip(&worn.normals) {
            assert_eq!(*n, normal_at(&grid, Vec2::new(p[0], -p[2])));
        }
        for face in worn.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|i| Vec3::from_array(worn.positions[i as usize]));
            let p = (a + b + c) / 3.;
            let height = player::surface(&grid, p).unwrap();
            assert!(
                (p.y - height - 0.013).abs() < 0.001,
                "floating patch at {p:?}"
            );
        }
    }
}

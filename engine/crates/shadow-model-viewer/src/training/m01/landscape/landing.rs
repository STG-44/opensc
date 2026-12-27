//! The old fishing landing. Keep the surveyed ramp and lamp positions.
use super::*;
use scenery::plank;

const IRON: u32 = 0x3b3e3a;
const HEMP: u32 = 0xa68e60;
const OAK: u32 = 0x846348;
const PAINT: u32 = 0x29534b;

// Rectangular rails, strakes, ropes and spars. End faces close exposed
// edges; all timber faces are quads so the normal map follows the grain.
pub(super) fn beam(batch: &mut Batch, a: Vec3, b: Vec3, width: f32, height: f32, tint: Vec3) {
    let axis = (b - a).normalize();
    let u = axis.cross(Vec3::Y).normalize_or(Vec3::X);
    let v = axis.cross(u) * (height * 0.5);
    let u = u * (width * 0.5);
    let corners = [-u - v, u - v, u + v, -u + v];
    for i in 0..4 {
        let (p, q) = (corners[i], corners[(i + 1) % 4]);
        batch.face([a + p, a + q, b + q, b + p], tint);
    }
    batch.face(corners.map(|p| b + p), tint);
    batch.face([a - u - v, a - u + v, a + u + v, a + u - v], tint);
}

fn line(batch: &mut Batch, a: Vec3, b: Vec3, slack: f32) {
    let mut last = a;
    for i in 1..=9 {
        let t = i as f32 / 9.;
        let p = a.lerp(b, t) - Vec3::Y * (slack * 4. * t * (1. - t));
        beam(batch, last, p, 0.021, 0.021, rgb(HEMP));
        last = p;
    }
}

fn binding(batch: &mut Batch, at: Vec3, radius: f32, tint: Vec3) {
    let d = radius * 2.;
    batch.solid(at, Vec3::new(d, 0.032, d), tint);
}

fn deck(grid: &TerrainGrid, level: f32, wood: &mut Batch, fittings: &mut Batch) {
    let plate = rgb(IRON);
    let board = |i| plank(grid, level, i);
    for i in 0..55 {
        let p = board(i);
        let tint = if matches!(i, 9 | 10 | 37) {
            rgb(0xb6956d)
        } else {
            rgb(0x90785e)
        };
        wood.solid(
            p,
            Vec3::new(2.38 + 0.048 * unit(i ^ 34), 0.12, 0.231),
            tint * (0.77 + unit(i ^ 74) * 0.41),
        );
        for side in [-1., 1.] {
            let nail = p + Vec3::new(side * 0.85, 0.061, 0.);
            for z in [-0.06, 0.06] {
                fittings.solid(nail + Vec3::Z * z, Vec3::new(0.024, 0.005, 0.024), plate);
            }
        }
    }
    for side in [-1., 1.] {
        let mut last = None;
        for i in [0, 12, 24, 36, 48, 54] {
            let p = board(i) + Vec3::X * 1.1 * side;
            let cap = p + Vec3::Y * (0.47 + 0.14 * unit(i ^ 63));
            let foot = p.with_y(level - 1.);
            let stain = p.with_y(level + 0.13 + unit(i ^ 715) * 0.046);
            beam(wood, foot, stain, 0.184, 0.184, rgb(0x39362a));
            beam(wood, stain, cap, 0.18, 0.18, rgb(0x65513e));
            binding(fittings, cap - Vec3::Y * 0.071, 0.095, plate);
            let support = p - Vec3::X * side * 0.25 - Vec3::Y * 0.15;
            if let Some(prev) = last {
                beam(wood, prev, support, 0.155, 0.18, rgb(0x574230));
            }
            last = Some(support);
            if i >= 24 {
                let end = p + Vec3::Y * 0.24;
                for dy in [0., 0.032, 0.064] {
                    binding(fittings, end + Vec3::Y * dy, 0.099, rgb(HEMP));
                }
                if side > 0. && (i == 36 || i == 54) {
                    let cleat = p + Vec3::new(-0.18, 0.14, 0.);
                    fittings.solid(cleat, Vec3::new(0.058, 0.16, 0.08), plate);
                    fittings.solid(
                        cleat + Vec3::Y * 0.073,
                        Vec3::new(0.064, 0.042, 0.32),
                        plate,
                    );
                }
            }
            if side < 0. && i >= 12 {
                line(
                    fittings,
                    board(if i == 54 { 48 } else { i - 12 }) + Vec3::new(-1.1, 0.29, 0.),
                    p + Vec3::Y * 0.29,
                    0.12,
                );
            }
        }
        for i in [24, 36, 48, 54] {
            let p = board(i) + Vec3::X * side * 1.1;
            beam(
                wood,
                p - Vec3::Y * 0.49,
                p + Vec3::new(-0.51 * side, -0.102, 0.),
                0.106,
                0.105,
                rgb(0x634b37),
            );
        }
    }
    for i in [0, 12, 24, 36, 48, 54] {
        wood.solid(
            board(i) - Vec3::Y * 0.277,
            Vec3::new(2.25, 0.12, 0.16),
            rgb(0x584531),
        );
    }
}

// Stations run from stem to transom, with rising sheer at both ends.
fn skiff(grid: &TerrainGrid, water: f32, wood: &mut Batch, fittings: &mut Batch) {
    let origin = Vec3::new(1762.34, water, -2399.);
    let sections = [
        (-2.2, 0.045, 0.57),
        (-1.86, 0.344, 0.49),
        (-1.32, 0.584, 0.433),
        (-0.69, 0.701, 0.405),
        (0., 0.733, 0.394),
        (0.74, 0.713, 0.406),
        (1.35, 0.626, 0.431),
        (1.92, 0.508, 0.451),
    ];
    let station = |(z, width, top): (f32, f32, f32), side: f32, row: usize| {
        let (radius, rise) = [
            (0.51, -0.13),
            (0.76, 0.19),
            (0.87, 0.47),
            (0.95, 0.74),
            (1., 1.),
        ][row];
        origin + Vec3::new(side * width * radius, top * rise, z)
    };
    for pair in sections.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        // A raised sole keeps the interior clear of the level water plane.
        let sole = |p, side| station(p, side, 1);
        wood.face(
            [sole(a, -1.), sole(b, -1.), sole(b, 1.), sole(a, 1.)],
            rgb(0x563f2e),
        );
        for side in [-1., 1.] {
            let at = |p, i| station(p, side, i);
            for (row, tint) in [0x162d2b, 0x23423e, PAINT, 0x396860]
                .into_iter()
                .enumerate()
            {
                let offset = Vec3::X * side * 0.012;
                wood.face(
                    [
                        at(a, row) + offset,
                        at(b, row) + offset,
                        at(b, row + 1),
                        at(a, row + 1),
                    ],
                    rgb(tint),
                );
            }
            let lip = Vec3::X * side * 0.027;
            beam(wood, at(a, 4), at(b, 4), 0.078, 0.046, rgb(0x996f43));
            beam(
                wood,
                at(a, 3) + lip,
                at(b, 3) + lip,
                0.027,
                0.032,
                rgb(0xc3ac74),
            );
            beam(wood, at(b, 1), at(b, 4) - lip, 0.046, 0.054, rgb(0x725131));
        }
    }
    for end in [sections[0], sections[7]] {
        wood.face(
            [
                station(end, -1., 0),
                station(end, 1., 0),
                station(end, 1., 4),
                station(end, -1., 4),
            ],
            rgb(PAINT),
        );
        beam(
            wood,
            station(end, -1., 4),
            station(end, 1., 4),
            0.07,
            0.045,
            rgb(OAK),
        );
    }
    for i in -3..=3 {
        wood.solid(
            origin + Vec3::new(i as f32 * 0.126, 0.111, 0.16),
            Vec3::new(0.112, 0.04, 2.85),
            rgb(0x705338) * (0.8 + unit((i + 3) as u32) * 0.39),
        );
    }
    for (z, half) in [(-1.16, 0.57), (0., 0.665), (1.19, 0.594)] {
        for offset in [-0.062, 0.062] {
            wood.solid(
                origin + Vec3::new(0., 0.33, z + offset),
                Vec3::new(half * 2., 0.045, 0.115),
                rgb(0xb68c57),
            );
        }
    }
    for s in [-1., 1.] {
        let centre = origin + Vec3::new(s * 0.255, 0.378, 0.);
        let axis = Vec3::new(-s * 0.117, 0., 1.);
        beam(
            wood,
            centre - axis * 1.31,
            centre + axis * 0.94,
            0.044,
            0.045,
            rgb(0xbd955b),
        );
        let blade = |z: f32, r: f32, dy: f32| centre + axis * z + Vec3::new(r, dy, 0.);
        for pair in [(0.88, 0.024), (1.05, 0.061), (1.37, 0.079), (1.435, 0.051)].windows(2) {
            let [(a, r), (b, w)] = [pair[0], pair[1]];
            for side in [-1., 1.] {
                let y = side * 0.013;
                wood.face(
                    [
                        blade(a, -r, y),
                        blade(b, -w, y),
                        blade(b, w, y),
                        blade(a, r, y),
                    ],
                    rgb(0xa07443),
                );
                wood.face(
                    [
                        blade(a, r * side, -0.013),
                        blade(b, w * side, -0.013),
                        blade(b, w * side, 0.013),
                        blade(a, r * side, 0.013),
                    ],
                    rgb(0x784f2f),
                );
            }
        }
        wood.face(
            [
                blade(1.435, -0.051, -0.013),
                blade(1.435, 0.051, -0.013),
                blade(1.435, 0.051, 0.013),
                blade(1.435, -0.051, 0.013),
            ],
            rgb(0x805839),
        );
        beam(
            fittings,
            centre - axis * 0.69,
            centre - axis * 0.53,
            0.055,
            0.055,
            rgb(0x62402a),
        );
        let lock = origin + Vec3::new(s * 0.72, 0.424, 0.37);
        fittings.solid(lock, Vec3::new(0.072, 0.088, 0.069), rgb(IRON));
    }
    for (i, point) in [(54, sections[0]), (36, sections[7])] {
        line(
            fittings,
            plank(grid, water, i) + Vec3::new(1.1, 0.27, 0.),
            station(point, -1., 4),
            0.13,
        );
    }
}

pub(super) fn lamp_post(grid: &TerrainGrid, water: f32) -> Vec3 {
    plank(grid, water, 48) - Vec3::X * 1.1
}

fn lantern(p: Vec3, wood: &mut Batch, fittings: &mut Batch) {
    wood.solid(
        p + Vec3::Y * 1.20,
        Vec3::new(0.11, 1.52, 0.11),
        rgb(0x5d412e),
    );
    let enamel = rgb(0x263f37);
    for (h, width) in [
        (0.59, 0.127),
        (1.83, 0.135),
        (1.92, 0.29),
        (2.12, 0.257),
        (2.335, 0.352),
    ] {
        binding(fittings, p + Vec3::Y * h, width * 0.5, enamel);
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            fittings.solid(
                p + Vec3::new(x * 0.12, 2.13, z * 0.12),
                Vec3::new(0.018, 0.414, 0.018),
                enamel,
            );
        }
    }
    let top = p + Vec3::Y * 2.443;
    for normal in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
        let side = normal.cross(Vec3::Y);
        let edge = p + Vec3::Y * 2.345 + normal * 0.179;
        fittings.face([edge - side * 0.179, edge + side * 0.179, top], enamel);
    }
    binding(fittings, top, 0.032, rgb(IRON));
}

pub(super) fn build(grid: &TerrainGrid, level: f32) -> (Batch, Batch) {
    let (mut wood, mut fittings) = (Batch::default(), Batch::default());
    deck(grid, level, &mut wood, &mut fittings);
    skiff(grid, level, &mut wood, &mut fittings);
    lantern(lamp_post(grid, level), &mut wood, &mut fittings);
    (wood, fittings)
}

pub(super) fn spawn(
    grid: &TerrainGrid,
    level: f32,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Finishes,
) {
    let (wood, fittings) = build(grid, level);
    commands.spawn((
        Name::new("Oak landing and moored skiff"),
        Mesh3d(meshes.add(wood.textured(Finish::Wood))),
        MeshMaterial3d(finishes.oak.clone()),
        ExposedSurface::Draining,
    ));
    commands.spawn((
        Name::new("Moorings and landing hardware"),
        Mesh3d(meshes.add(fittings.finish())),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.67,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        ExposedSurface::Draining,
    ));
}

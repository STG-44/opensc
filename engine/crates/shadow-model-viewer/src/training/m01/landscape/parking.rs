//! Static, unbranded village cars in parallel parking bays. Coordinates are
//! east/north here. The model faces local +X with the right side at +Z.
use super::*;

pub(super) struct Bay {
    pub(super) centre: Vec2,
    pub(super) heading: Vec2,
    lane: [Vec2; 2],
    anchor: Vec2,
    color: u32,
    estate: bool,
}

const WIDTH: f32 = 2.24;
const TAPER: [f32; 4] = [-5.3, -3.25, 3.25, 5.3];

pub(super) fn prepare(world: &mut Landscape, grid: &mut TerrainGrid) -> Result<(), &'static str> {
    // An approximate point on the desired side identifies both the street
    // and the direction of traffic, even on a bend.
    for (x, north, color, estate) in [
        (2104., 2217., 0x914a39, true),
        (2149., 2208., 0x496c79, false),
        (2153., 2259., 0xd0c4a2, true),
        (2182., 2214., 0x3b5a4e, false),
        (2249., 2198., 0x9c843e, true),
    ] {
        let hint = Vec2::new(x, north);
        let (lane, anchor, half) =
            world
                .roads
                .iter()
                .filter(|r| !matches!(r.surface, Surface::Trail))
                .flat_map(|r| {
                    r.points
                        .windows(2)
                        .map(move |p| (p, r.surface.width() * 0.5))
                })
                .filter_map(|(p, half)| {
                    let d = (p[1] - p[0]).normalize();
                    let t = d.dot(hint - p[0]);
                    let anchor = p[0] + d * t;
                    (t > 6. && t < p[1].distance(p[0]) - 6. && anchor.distance(hint) < 5.5)
                        .then_some(([p[0], p[1]], anchor, half))
                })
                .min_by(|a, b| {
                    a.1.distance_squared(hint)
                        .total_cmp(&b.1.distance_squared(hint))
                })
                .ok_or("parking bay misses its street")?;
        let right = (hint - anchor)
            .try_normalize()
            .ok_or("ambiguous parking side")?;
        let heading = right.perp();
        let centre = anchor + right * (half + WIDTH * 0.5);
        // Ease the crossfall only at the shoulder, preserving the longitudinal
        // road grade. Navigation, tyres and the pavement use the same grid.
        let level = ground(grid, centre).y;
        let grade =
            ((ground(grid, centre + heading * 3.).y - ground(grid, centre - heading * 3.).y) / 6.)
                .clamp(-0.1, 0.1);
        let cell = (centre / 4.).as_ivec2();
        for j in cell.y - 2..=cell.y + 2 {
            for i in cell.x - 2..=cell.x + 2 {
                let rel = Vec2::new(i as f32, j as f32) * 4. - centre;
                let along = rel.dot(heading);
                let blend = (1. - crate::environment::smooth(4., 7.5, along.abs()))
                    * (1. - crate::environment::smooth(3.7, 7., rel.dot(right).abs()));
                let z = &mut grid.heights[j as usize * grid.config.width + i as usize];
                *z = z.lerp((level + along * grade) / WORLD_SCALE, blend);
            }
        }
        // The navigation grid stores axis-aligned rectangles. A single box
        // around an angled car also blocks part of the road and footway.
        let third = 2.12 / 3.;
        for section in [-2., 0., 2.] {
            world.add_bounds(
                centre + heading * (section * third),
                heading.abs() * third + right.abs() * 0.89,
            );
        }
        world.parking.push(Bay {
            centre,
            heading,
            lane,
            anchor,
            color,
            estate,
        });
    }
    Ok(())
}

pub(super) fn paving(
    world: &Landscape,
    mut patch: impl FnMut(Ground, [Vec2; 4], Vec3, f32, roads::Band),
) {
    // The kerb and footway detour behind the parked car. Outside the centre
    // the gravel turnout meets the roadside directly.
    for road in &world.roads {
        let half = road.surface.width() * 0.5;
        let normal = |i: usize| {
            let before = road.points[i.saturating_sub(1)];
            let after = road.points[(i + 1).min(road.points.len() - 1)];
            (after - before).normalize().perp()
        };
        for (i, pair) in road.points.windows(2).enumerate() {
            let urban = matches!(road.surface, Surface::Asphalt)
                && pair[0].x >= 2064.
                && pair[1].x <= 2230.;
            let axis = (pair[1] - pair[0]).normalize();
            for sign in [-1., 1.] {
                let outward = axis.perp() * sign;
                let mut sections = vec![(pair[0], normal(i) * sign, 0.)];
                for bay in world
                    .parking
                    .iter()
                    .filter(|b| b.lane == pair && (b.centre - b.anchor).dot(outward) > 0.)
                {
                    let points = TAPER.map(|t| bay.anchor + axis * t);
                    let [a, b, c, d] = points;
                    patch(
                        if urban { Ground::Stone } else { Ground::Gravel },
                        [
                            a + outward * (half - 0.1),
                            d + outward * (half - 0.1),
                            c + outward * (half + WIDTH + 0.2),
                            b + outward * (half + WIDTH + 0.2),
                        ],
                        rgb(if urban { 0x67655f } else { 0x897c68 }),
                        0.026,
                        if urban {
                            roads::Band::Setts(axis, 2.2)
                        } else {
                            roads::Band::Lane
                        },
                    );
                    sections.extend([
                        (a, outward, 0.),
                        (b, outward, WIDTH),
                        (c, outward, WIDTH),
                        (d, outward, 0.),
                    ]);
                }
                if !urban {
                    continue;
                }
                sections.push((pair[1], normal(i + 1) * sign, 0.));
                sections.sort_by(|a, b| axis.dot(a.0).total_cmp(&axis.dot(b.0)));
                for interval in sections.windows(2) {
                    let [(p, n, u), (q, m, v)] = [interval[0], interval[1]];
                    // R232: rectangular flags between a kerb and rough setts.
                    for (inside, outside, tint, lift, finish) in [
                        (3.04, 3.26, 0xc3bca9, 0.038, roads::Band::Slabs(axis)),
                        (3.26, 3.59, 0x77746d, 0.034, roads::Band::Setts(axis, 2.12)),
                        (3.59, 4.35, 0xaba69e, 0.034, roads::Band::Slabs(axis)),
                        (4.35, 4.7, 0x77746d, 0.034, roads::Band::Setts(axis, 2.12)),
                    ] {
                        patch(
                            Ground::Stone,
                            [
                                p + n * (inside + u),
                                q + m * (inside + v),
                                q + m * (outside + v),
                                p + n * (outside + u),
                            ],
                            rgb(tint),
                            lift,
                            finish,
                        );
                    }
                }
            }
        }
    }
}

fn wheel(batch: &mut Batch, p: Vec3, side: f32) {
    let trim = rgb(0x252624);
    let axle = Vec3::Z * side;
    for i in 0..12 {
        let rim = |j: u32| {
            let (s, c) = (j as f32 * std::f32::consts::TAU / 12.).sin_cos();
            Vec3::new(c, s, 0.) * 0.32
        };
        let (a, b) = (rim(i), rim(i + 1));
        batch.face([p + a, p + b, p + b - axle * 0.2, p + a - axle * 0.2], trim);
        batch.face([p + a, p + b, p], trim);
        let cap = p + axle * 0.012;
        batch.face([cap + a * 0.59, cap + b * 0.59, cap], rgb(0xada695));
    }
}

fn car(batch: &mut Batch, panes: &mut Batch, paint: Vec3, estate: bool) {
    let glass = rgb(0x314250);
    let trim = rgb(0x2e3432);
    batch.solid(Vec3::Y * 0.604, Vec3::new(4.08, 0.61, 1.67), paint);
    let rear = if estate { -1.95 } else { -1.4 };
    let roof_rear = if estate { -1.82 } else { -1.05 };
    let roof_front = 0.61;
    let height = if estate { 1.48 } else { 1.38 };
    let roof = Vec3::new((roof_rear + roof_front) * 0.5, height, 0.);
    batch.solid(
        roof,
        Vec3::new(roof_front - roof_rear + 0.08, 0.087, 1.56),
        paint,
    );
    for side in [-1., 1.] {
        let low = |x| Vec3::new(x, 0.90, 0.81 * side);
        let top = |x| Vec3::new(x, height, 0.74 * side);
        panes.face(
            [low(rear), low(1.17), top(roof_front), top(roof_rear)],
            glass,
        );
        for (x, y) in [(rear, roof_rear), (-0.34, -0.34), (1.17, roof_front)] {
            let d = Vec3::X * 0.043;
            let o = Vec3::Z * side * 0.014;
            batch.face(
                [
                    low(x) - d + o,
                    low(x) + d + o,
                    top(y) + d + o,
                    top(y) - d + o,
                ],
                paint,
            );
        }
        batch.solid(
            Vec3::new(0., 0.71, side * 0.84),
            Vec3::new(4., 0.065, 0.039),
            trim,
        );
        batch.solid(
            Vec3::new(side * 2.05, 0.42, 0.),
            Vec3::new(0.13, 0.17, 1.74),
            trim,
        );
        for sign in [-1., 1.] {
            batch.solid(
                Vec3::new(side * 2.055, 0.74, sign * 0.61),
                Vec3::new(0.05, 0.16, 0.36),
                rgb(if side > 0. { 0xffe5ad } else { 0x9a2920 }),
            );
        }
        for x in [-1.34, 1.34] {
            wheel(batch, Vec3::new(x, 0.32, 0.88 * side), side);
        }
    }
    for (x, y) in [(rear, roof_rear), (1.17, roof_front)] {
        panes.face(
            [
                Vec3::new(x, 0.9, -0.81),
                Vec3::new(x, 0.9, 0.81),
                Vec3::new(y, height, 0.74),
                Vec3::new(y, height, -0.74),
            ],
            glass,
        );
    }
    batch.solid(Vec3::new(2.06, 0.72, 0.), Vec3::new(0.06, 0.22, 0.75), trim);
}

pub(super) fn draw(world: &Landscape, grid: &TerrainGrid, batch: &mut Batch, panes: &mut Batch) {
    for bay in &world.parking {
        // Fit a rigid body to both axles instead of warping the silhouette.
        let sample = |offset: Vec2| ground(grid, bay.centre + offset);
        let axle = bay.heading * 1.34;
        let side = -bay.heading.perp() * 0.81;
        let face = (sample(axle) - sample(-axle)).normalize();
        let right = sample(side) - sample(-side);
        let normal = right.cross(face).normalize();
        let rotation = Mat3::from_cols(face, normal, face.cross(normal));
        let base = sample(Vec2::ZERO) + Vec3::Y * 0.026;
        let start = batch.positions.len();
        let glass_start = panes.positions.len();
        car(batch, panes, rgb(bay.color), bay.estate);
        for (part, offset) in [(&mut *batch, start), (&mut *panes, glass_start)] {
            for p in &mut part.positions[offset..] {
                *p = (base + rotation * Vec3::from_array(*p)).to_array();
            }
            for n in &mut part.normals[offset..] {
                *n = (rotation * Vec3::from_array(*n)).to_array();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode};
    use super::*;
    use crate::navigation;

    #[test]
    fn cars_follow_right_hand_traffic_and_leave_the_pavement_clear() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let nav = navigation::World::blockout(&grid, &site, 1.8);
        assert_eq!(world.parking.len(), 5);
        for bay in &world.parking {
            let offset = bay.centre - bay.anchor;
            let axis = (bay.lane[1] - bay.lane[0]).normalize();
            assert!(axis.dot(bay.heading).abs() > 0.999);
            assert!(bay.heading.perp_dot(offset) < 0.);
            let p = ground(&grid, bay.centre);
            assert!(world.blocked(p, p));
            for yard in &world.yards {
                assert!(
                    yard.path[2].distance(bay.anchor) > yard.half_width() + TAPER[3],
                    "bay at {p} touches the entrance from {}",
                    yard.path[2]
                );
            }
            for stop in world.buildings.iter().filter(|b| b.kind == Kind::Stop) {
                assert!(stop.base.xz().distance(Vec2::new(p.x, p.z)) > 18.);
            }
            let right = offset.normalize();
            let a = ground(&grid, bay.centre + right * 0.81);
            let b = ground(&grid, bay.centre - right * 0.81);
            assert!((a.y - b.y).abs() < 0.08, "excessive crossfall at {p}");
            for side in [-1., 1.] {
                let pt = bay.centre + right * 2.06 * side;
                let from = ground(&grid, pt - axis * 3.2);
                let to = ground(&grid, pt + axis * 3.2);
                assert!(nav.clear(from, to), "blocked beside {p}, side {side}");
            }
        }
    }
}

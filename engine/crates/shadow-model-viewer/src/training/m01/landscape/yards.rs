//! Authored door-to-street connections, garden boundaries and village details.
use super::*;

const LAMPS: [(f32, f32); 8] = [
    (2066., 2221.),
    (2088., 2209.),
    (2110., 2218.),
    (2127., 2207.),
    (2150., 2217.),
    (2173., 2206.),
    (2204., 2211.),
    (2229., 2195.),
];

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Style {
    Open,
    Timber,
    Garden,
    Hedge,
    Paved,
    Drive,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Frontage {
    pub(super) site: Vec2,
    street: Vec2,
    pub(super) terrace_height: Option<f32>,
    pub(super) facade: Option<houses::Facade>,
    style: Style,
}

pub(super) struct Yard {
    building: usize,
    style: Style,
    // Centre of the door, bend outside the gate, and point on the road.
    pub(super) path: [Vec2; 3],
}

impl Yard {
    pub(super) fn kind(&self, world: &Landscape) -> Kind {
        world.buildings[self.building].kind
    }
    pub(super) fn enclosed(&self) -> bool {
        matches!(self.style, Style::Timber | Style::Garden | Style::Hedge)
    }
    pub(super) fn half_width(&self) -> f32 {
        match self.style {
            Style::Drive => 2.22,
            Style::Paved => 1.34,
            _ => 0.76,
        }
    }
    fn facing(&self) -> Vec2 {
        (self.path[1] - self.path[0]).normalize()
    }
    fn boundaries(&self) -> [(Vec2, Vec2); 4] {
        let north = self.facing();
        let gate = self.path[0] + north * 3.4;
        let x = Vec2::X * 6.35;
        let gap = Vec2::X * 1.24;
        let back = gate - north * 11.8;
        [
            (gate - gap, gate - x),
            (gate + gap, gate + x),
            (gate - x, back - x),
            (gate + x, back + x),
        ]
    }
}

// Store an approximate junction in the plan. Snap it to the surveyed centreline
// so small road edits do not leave a gap at the shoulder.
fn nearest(roads: &[Road], target: Vec2) -> Option<Vec2> {
    roads
        .iter()
        .flat_map(|road| road.points.windows(2))
        .map(|pair| {
            let d = pair[1] - pair[0];
            pair[0] + d * ((target - pair[0]).dot(d) / d.length_squared()).clamp(0., 1.)
        })
        .min_by(|a, b| {
            a.distance_squared(target)
                .total_cmp(&b.distance_squared(target))
        })
        .filter(|point| point.distance(target) <= 2.)
}

pub(super) fn prepare(world: &mut Landscape, frontages: Vec<Frontage>) -> Result<(), &'static str> {
    for Frontage {
        site,
        street,
        style,
        ..
    } in frontages
    {
        let index = world
            .buildings
            .iter()
            .position(|b| Vec2::new(b.base.x, -b.base.z) == site)
            .ok_or("unknown Waldbrück frontage")?;
        if world.yards.iter().any(|y| y.building == index) {
            return Err("duplicate Waldbrück frontage");
        }
        let building = &world.buildings[index];
        let junction = nearest(&world.roads, street).ok_or("Waldbrück entrance misses the road")?;
        let outward = Vec2::Y * (street.y - site.y).signum();
        let door = site + outward * (building.size.z * 0.5);
        let distance = (junction - door).dot(outward);
        if distance < 1. || junction.distance(door) > 40. {
            return Err("invalid Waldbrück approach");
        }
        let bend = door + outward * (distance * 0.78).min(5.65);
        let yard = Yard {
            building: index,
            style,
            path: [door, bend, junction],
        };
        let kind = building.kind;
        if yard.enclosed() {
            if kind != Kind::Cottage || bend.distance(door) < 4.5 {
                return Err("insufficient front garden clearance");
            }
            for (a, b) in yard.boundaries() {
                let radius = if style == Style::Hedge { 0.30 } else { 0.085 };
                world.add_bounds((a + b) * 0.5, (a - b).abs() * 0.5 + Vec2::splat(radius));
            }
        }
        if kind == Kind::Bakery {
            world.add_bounds(bicycle_site(&yard), Vec2::new(0.96, 0.28));
        }
        if kind == Kind::Shop {
            for side in [-1., 1.] {
                world.add_bounds(
                    door + outward * 1.12 + Vec2::X * side * 2.67,
                    Vec2::new(1.25, 0.33),
                );
            }
        }
        world.yards.push(yard);
    }
    for (x, north) in LAMPS {
        world.add_bounds(Vec2::new(x, north), Vec2::splat(0.14));
    }
    Ok(())
}

pub(super) fn strip(
    batch: &mut Batch,
    grid: &TerrainGrid,
    a: Vec2,
    b: Vec2,
    half: f32,
    color: Vec3,
    lift: f32,
) {
    let side = (b - a).normalize().perp() * half;
    roads::project(
        batch,
        grid,
        [a - side, b - side, b + side, a + side],
        color,
        lift,
    );
}

pub(super) fn surfaces(yard: &Yard, mut patch: impl FnMut(Ground, [Vec2; 4], Vec3, f32)) {
    let [door, bend, junction] = yard.path;
    let half = yard.half_width();
    let a = (bend - door).normalize().perp();
    let b = (junction - bend).normalize().perp();
    let m = (a + b) / (1. + a.dot(b));
    let shade = match yard.style {
        Style::Drive => 0x77736a,
        Style::Paved => 0xb6aa95,
        Style::Hedge => 0xb59a7a,
        _ => 0x9a856e,
    };
    for (p, q, u, v) in [(door, bend, a, m), (bend, junction, m, b)] {
        patch(
            match yard.style {
                Style::Drive => Ground::Gravel,
                Style::Paved => Ground::Stone,
                _ => Ground::Trail,
            },
            [p - u * half, q - v * half, q + v * half, p + u * half],
            rgb(shade),
            0.011,
        );
        if yard.style == Style::Drive {
            for offset in [-0.87, 0.87] {
                let left = offset - 0.19;
                let right = offset + 0.19;
                patch(
                    Ground::Gravel,
                    [p + u * left, q + v * left, q + v * right, p + u * right],
                    rgb(0x635f56),
                    0.015,
                );
            }
        }
    }
    let mut strip = |a: Vec2, b: Vec2, half: f32, color, lift| {
        let side = (b - a).normalize().perp() * half;
        patch(
            Ground::Stone,
            [a - side, b - side, b + side, a + side],
            color,
            lift,
        );
    };
    if matches!(yard.style, Style::Drive | Style::Paved) {
        let radius = if yard.style == Style::Drive {
            5.45
        } else {
            4.4
        };
        strip(
            door,
            door + yard.facing() * 3.55,
            radius,
            rgb(0x867c70),
            0.007,
        );
    } else if yard.enclosed() {
        for i in 0..6 {
            let p = door + yard.facing() * (0.73 + 0.43 * i as f32);
            strip(
                p,
                p + yard.facing() * 0.37,
                0.56,
                rgb(0xbbad96) * (0.89 + 0.11 * unit(i)),
                0.022,
            );
        }
    }
}

fn rail(batch: &mut Batch, a: Vec3, b: Vec3, height: f32, depth: f32, tint: Vec3) {
    let normal = (b - a).cross(Vec3::Y).normalize() * depth * 0.5;
    let up = Vec3::Y * height * 0.5;
    for side in [-1., 1.] {
        let n = normal * side;
        let v = up * side;
        batch.face([a + n - v, b + n - v, b + n + v, a + n + v], tint);
        batch.face([a + v + n, b + v + n, b + v - n, a + v - n], tint);
    }
}

fn boundary(batch: &mut Batch, grid: &TerrainGrid, a: Vec2, b: Vec2, style: Style, seed: u32) {
    let count = (a.distance(b) / 1.95).ceil() as u32;
    let point = |t: f32| ground(grid, a.lerp(b, t / count as f32));
    let wood = rgb(if style == Style::Garden {
        0x967051
    } else {
        0x574137
    });
    for i in 0..=count {
        let p = point(i as f32);
        batch.solid(p + Vec3::Y * 0.43, Vec3::new(0.15, 1.08, 0.15), wood);
        batch.solid(
            p + Vec3::Y * 0.986,
            Vec3::new(0.18, 0.065, 0.18),
            rgb(0x423732),
        );
        if i == count {
            break;
        }
        let next = point(i as f32 + 1.);
        if style == Style::Hedge {
            for j in 0..5 {
                let foot = point(i as f32 + j as f32 * 0.2 + 0.1);
                let tint = rgb(0x455b32) * (0.84 + unit(seed ^ i ^ j) * 0.32);
                batch.crown(
                    foot - Vec3::Y * 0.28,
                    0.48,
                    1.37 + 0.16 * unit(seed + i + j),
                    tint,
                    6,
                    true,
                );
            }
        } else {
            for y in [0.31, 0.75] {
                let offset = Vec3::Y * y;
                rail(batch, p + offset, next + offset, 0.12, 0.07, wood);
            }
            if style == Style::Garden {
                for j in 0..7 {
                    let base = point(i as f32 + (j as f32 + 0.5) / 7.);
                    let width = (b - a).normalize().abs();
                    let shape = Vec3::new(0.06 + 0.09 * width.x, 0.84, 0.06 + 0.09 * width.y);
                    batch.solid(
                        base + Vec3::Y * 0.47,
                        shape,
                        wood * (1. + unit(seed + j) * 0.3),
                    );
                }
            }
        }
    }
}

fn garden(yard: &Yard, batch: &mut Batch, soil: &mut Batch, grid: &TerrainGrid) {
    let seed = yard.building as u32 * 83;
    let door = yard.path[0];
    let front = yard.facing();
    let at = |x: f32, t: f32| door + Vec2::X * x + front * t;
    for (a, b) in yard.boundaries() {
        boundary(batch, grid, a, b, yard.style, seed);
    }
    let paint = rgb([0x31504e, 0x813f2e, 0x405932][yard.building % 3]);
    let post = ground(grid, at(1.43, 3.4));
    batch.solid(post + Vec3::Y * 1.06, Vec3::new(0.45, 0.37, 0.28), paint);
    batch.solid(
        post + Vec3::Y * 1.26,
        Vec3::new(0.5, 0.055, 0.33),
        rgb(0x33342d),
    );
    batch.solid(
        post + Vec3::new(0., 1.13, -front.y * 0.148),
        Vec3::new(0.3, 0.042, 0.025),
        rgb(0xc6b997),
    );
    for side in [-1., 1.] {
        if yard.style == Style::Garden || (yard.style == Style::Timber && side < 0.) {
            for row in 0..3 {
                let pos = 1.08 + 0.68 * row as f32;
                strip(
                    soil,
                    grid,
                    at(1.72 * side, pos),
                    at(4.97 * side, pos),
                    0.28,
                    rgb(0x503727),
                    0.024,
                );
                for plant in 0..7 {
                    let origin = ground(grid, at((1.92 + plant as f32 * 0.46) * side, pos));
                    let leaf = rgb([0x798840, 0x4f6c39, 0x8b6533][row as usize]);
                    batch.crown(
                        origin - Vec3::Y * 0.05,
                        0.22,
                        0.31 + unit(seed + plant) * 0.15,
                        leaf,
                        5,
                        true,
                    );
                }
            }
        } else {
            for j in 0..6 {
                let p = ground(
                    grid,
                    at((2. + j as f32 * 0.59) * side, 1.29 + unit(seed + j) * 0.52),
                );
                batch.crown(
                    p - Vec3::Y * 0.25,
                    0.53,
                    0.95 + unit(seed + j) * 0.54,
                    rgb(0x54622b),
                    6,
                    true,
                );
            }
        }
        let ledge = ground(grid, at(3. * side, 0.26)) + Vec3::Y * 0.78;
        batch.solid(ledge, Vec3::new(1.52, 0.17, 0.29), paint);
        for j in 0..6 {
            let flower = ledge + Vec3::new(j as f32 * 0.25 - 0.625, 0.05, 0.);
            batch.crown(flower, 0.16, 0.21, rgb(0x3d5626), 5, true);
            batch.crown(
                flower + Vec3::Y * 0.11,
                0.095,
                0.15,
                rgb([0xc45436, 0xd69842, 0xe5ba96][(j + seed) as usize % 3]),
                5,
                true,
            );
        }
    }
}

pub(super) fn draw(
    world: &Landscape,
    grid: &TerrainGrid,
    detail: &mut Batch,
    paving: &mut roads::Roads,
    glass: &mut Batch,
    commands: &mut Commands,
) {
    for yard in &world.yards {
        surfaces(yard, |material, corners, color, lift| {
            if material == Ground::Stone && yard.style == Style::Paved {
                paving.lay(
                    grid,
                    material,
                    corners,
                    color * 0.57,
                    lift,
                    roads::Band::Setts(Vec2::X, 2.38),
                );
            } else {
                roads::project(&mut paving.track, grid, corners, color, lift);
            }
        });
        if yard.enclosed() {
            garden(yard, detail, &mut paving.track, grid);
        }
    }
    street(world, grid, detail, glass, commands);
}

fn bicycle_site(yard: &Yard) -> Vec2 {
    yard.path[0] + yard.facing() * 0.76 - Vec2::X * 2.84
}

// R029: a plain roadster by a plaster wall. Both tyres touch the forecourt,
// even where the lane drops away from the shop.
fn bicycle(batch: &mut Batch, grid: &TerrainGrid, p: Vec2) {
    use landing::beam;
    let ground_at = |x| ground(grid, p + Vec2::X * x) + Vec3::Y * 0.018;
    let rear = ground_at(-0.54) + Vec3::Y * 0.346;
    let front = ground_at(0.54) + Vec3::Y * 0.346;
    let frame = rgb(0x26494d);
    let chrome = rgb(0xb4b5aa);
    let rubber = rgb(0x242425);
    let crank = rear.lerp(front, 0.42) - Vec3::Y * 0.054;
    let saddle = crank + Vec3::new(-0.15, 0.65, 0.);
    let fork = front + Vec3::new(-0.18, 0.61, 0.);
    let ring = |i: u32| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 32.).sin_cos();
        Vec3::new(c, s, 0.)
    };
    for hub in [rear, front] {
        for i in 0..32 {
            let (a, b) = (ring(i), ring(i + 1));
            beam(batch, hub + a * 0.326, hub + b * 0.326, 0.041, 0.04, rubber);
            beam(
                batch,
                hub + a * 0.298,
                hub + b * 0.298,
                0.029,
                0.016,
                chrome,
            );
            if i % 2 == 0 {
                beam(batch, hub, hub + a * 0.294, 0.005, 0.005, chrome);
            }
        }
    }
    let stem = fork - Vec3::Y * 0.156;
    let seat = saddle - Vec3::Y * 0.123;
    for (a, b) in [
        (rear, seat),
        (rear, crank),
        (crank, saddle),
        (seat, stem),
        (crank, stem),
        (front, fork),
    ] {
        beam(batch, a, b, 0.036, 0.036, frame);
    }
    let rack = rear + Vec3::Y * 0.41;
    beam(batch, rear, rack, 0.018, 0.02, chrome);
    batch.solid(rack, Vec3::new(0.41, 0.032, 0.16), frame);
    batch.solid(saddle, Vec3::new(0.23, 0.077, 0.156), rgb(0x40281e));
    let bar = fork + Vec3::Y * 0.136;
    beam(batch, fork, bar, 0.028, 0.028, chrome);
    beam(
        batch,
        bar - Vec3::Z * 0.25,
        bar + Vec3::Z * 0.25,
        0.023,
        0.023,
        chrome,
    );
    for sign in [-1., 1.] {
        let grip = bar + Vec3::Z * sign * 0.25;
        beam(batch, grip, grip - Vec3::X * 0.116, 0.032, 0.032, rubber);
        let pedal = crank + Vec3::Z * sign * 0.125 - Vec3::Y * sign * 0.136;
        beam(batch, crank, pedal, 0.024, 0.03, chrome);
        batch.solid(pedal, Vec3::new(0.068, 0.039, 0.093), rubber);
    }
    beam(
        batch,
        crank,
        ground_at(-0.18) + Vec3::Z * 0.18,
        0.019,
        0.019,
        chrome,
    );
}

fn street(
    world: &Landscape,
    grid: &TerrainGrid,
    batch: &mut Batch,
    glass: &mut Batch,
    commands: &mut Commands,
) {
    let metal = rgb(0x334441);
    for (x, north) in LAMPS {
        let p = ground(grid, Vec2::new(x, north));
        batch.solid(p + Vec3::Y * 0.24, Vec3::new(0.29, 0.59, 0.29), metal);
        batch.solid(p + Vec3::Y * 2.21, Vec3::new(0.105, 4.44, 0.105), metal);
        glass.solid(p + Vec3::Y * 4.54, Vec3::new(0.31, 0.41, 0.31), Vec3::ONE);
        batch.solid(p + Vec3::Y * 4.78, Vec3::new(0.51, 0.09, 0.51), metal);
        commands.spawn((
            Name::new("Waldbrück street light"),
            OutdoorLamp(36_000.),
            PointLight {
                color: Color::srgb(1., 0.77, 0.45),
                intensity: 0.,
                range: 15.,
                ..default()
            },
            Transform::from_translation(p + Vec3::Y * 4.46),
        ));
    }
    for yard in &world.yards {
        let b = &world.buildings[yard.building];
        if b.kind == Kind::Bakery {
            bicycle(batch, grid, bicycle_site(yard));
        }
        if !matches!(b.kind, Kind::Shop | Kind::Clinic | Kind::Inn) {
            continue;
        }
        let dir = -yard.facing().y;
        let entrance = b.base + Vec3::Z * dir * b.size.z * 0.5;
        let color = rgb(match b.kind {
            Kind::Clinic => 0x2f6854,
            Kind::Inn => 0x395046,
            _ => 0x9a402e,
        });
        let linen = rgb(0xe9d6af);
        let top = entrance + Vec3::Y * 2.89;
        for j in -7..=7 {
            let p = top + Vec3::X * (j as f32 * 0.54);
            let lip = p + Vec3::new(0., -0.47, dir * 1.62);
            let tint = if j % 2 == 0 { color } else { linen };
            let width = Vec3::X * 0.27;
            batch.face([p - width, p + width, lip + width, lip - width], tint);
            batch.solid(lip - Vec3::Y * 0.093, Vec3::new(0.54, 0.19, 0.06), tint);
        }
        if b.kind == Kind::Clinic {
            let sign = top + Vec3::new(0., 0.54, 0.12 * dir);
            batch.solid(sign, Vec3::new(0.99, 0.99, 0.14), color);
            batch.solid(
                sign + Vec3::Z * dir * 0.08,
                Vec3::new(0.23, 0.74, 0.06),
                linen,
            );
            batch.solid(
                sign + Vec3::Z * dir * 0.08,
                Vec3::new(0.74, 0.23, 0.06),
                linen,
            );
        }
        if b.kind == Kind::Shop {
            for side in [-1., 1.] {
                for j in 0..3 {
                    let p = ground(
                        grid,
                        yard.path[0]
                            + Vec2::X * side * (1.81 + 0.86 * j as f32)
                            + yard.facing() * 1.12,
                    );
                    batch.solid(
                        p + Vec3::Y * 0.43,
                        Vec3::new(0.77, 0.85, 0.66),
                        rgb(0x91603c),
                    );
                    for k in 0..9 {
                        let fruit = p + Vec3::new(
                            (k % 3) as f32 * 0.19 - 0.19,
                            0.8,
                            (k / 3) as f32 * 0.18 - 0.18,
                        );
                        batch.crown(
                            fruit,
                            0.105,
                            0.19,
                            rgb([0xba3925, 0x9aaf55, 0xd89633][j]),
                            5,
                            true,
                        );
                    }
                }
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
    fn doors_are_reachable_through_open_gates_from_the_street() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let nav = navigation::World::blockout(&grid, &site, 1.8);
        assert_eq!(world.yards.len(), 36);
        assert_eq!(world.yards.iter().filter(|y| y.enclosed()).count(), 25);
        for yard in &world.yards {
            let [door, bend, junction] = yard.path;
            let goal = ground(&grid, door + yard.facing() * 0.92);
            let street = ground(&grid, junction);
            let corner = ground(&grid, bend);
            assert!(
                nav.clear(street, corner) && nav.clear(corner, goal),
                "obstructed path from {junction} to {door}"
            );
            assert!(
                navigation::find_path(
                    street,
                    goal,
                    Vec2::splat(SIZE),
                    |p| player::surface(&grid, p),
                    |a, b| nav.clear(a, b)
                )
                .is_some(),
                "no path to {door}"
            );
            if yard.enclosed() {
                for (a, b) in yard.boundaries() {
                    let point = (a + b) * 0.5;
                    let n = (a - b).normalize().perp();
                    assert!(
                        !nav.clear(ground(&grid, point - n), ground(&grid, point + n)),
                        "open fence at {point}"
                    );
                }
            }
        }
    }
}

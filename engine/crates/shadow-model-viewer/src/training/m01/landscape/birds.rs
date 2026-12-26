//! Cosmetic magpies at the lake and in the village. Never create tactical
//! contacts, path blockers or persistent NPC records.
use super::*;
use crate::environment::{Weather, vegetation::perch_offset};
use crate::training::MapCamera;

#[derive(Component)]
pub(in crate::training::m01) struct Magpie {
    seats: [(Vec3, f32); 2],
    current: usize,
    departing: Option<f64>,
    settled: f64,
    last: f64,
}

impl Magpie {
    fn new(seats: [(Vec3, f32); 2]) -> Self {
        Self {
            seats,
            current: 0,
            departing: None,
            settled: -30.,
            last: 0.,
        }
    }

    fn advance(&mut self, now: f64, alarm: bool, safe: bool) -> Option<f32> {
        if now < self.last {
            *self = Self::new(self.seats);
        }
        if now > self.last && alarm && safe && self.departing.is_none() && now - self.settled > 3. {
            self.departing = Some(now);
        }
        self.last = now;
        let start = self.departing?;
        let duration = 0.5 + self.seats[0].0.distance(self.seats[1].0) / 6.8;
        let t = ((now - start) as f32 / duration).clamp(0., 1.);
        if t >= 1. {
            self.current = 1 - self.current;
            self.departing = None;
            self.settled = now;
            return None;
        }
        Some(t)
    }
}

fn route(world: &Landscape, grid: &TerrainGrid, target: Vec2, occupied: &[Vec3]) -> Option<Magpie> {
    let mut candidates: Vec<_> = world
        .woods
        .iter()
        .flatten()
        .filter(|tree| {
            tree.variety < 12
                && tree.foot.xz().distance_squared(target) < 47. * 47.
                && !occupied.contains(&tree.perch().0)
        })
        .collect();
    candidates.sort_by(|a, b| {
        a.foot
            .xz()
            .distance_squared(target)
            .total_cmp(&b.foot.xz().distance_squared(target))
    });
    candidates.iter().find_map(|first| {
        let a = first.perch();
        let second = candidates
            .iter()
            .filter_map(|other| {
                let b = other.perch();
                let d = a.0.distance(b.0);
                if !(8.5..23.).contains(&d) {
                    return None;
                }
                for i in 1..20 {
                    let p = flight(a.0, b.0, i as f32 / 20.);
                    if player::surface(grid, p).is_none_or(|y| p.y < y + 0.8) || world.blocked(p, p)
                    {
                        return None;
                    }
                }
                Some((d, b))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))?;
        Some(Magpie::new([a, second.1]))
    })
}

fn flight(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t) + Vec3::Y * (4. * t * (1. - t) * 3.4)
}

fn oval(body: &mut Batch, centre: Vec3, radii: Vec3, tint: Vec3) {
    let at = |i: u32, j: u32| {
        let (s, c) = (std::f32::consts::TAU * (i % 10) as f32 / 10.).sin_cos();
        let (h, r) = (std::f32::consts::PI * (j as f32 / 6. - 0.5)).sin_cos();
        centre + radii * Vec3::new(c * r, h, -s * r)
    };
    for i in 0..10 {
        for j in 0..6 {
            let c = tint * if j < 2 { 0.69 } else { 1. };
            body.face([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], c);
        }
    }
}

fn model() -> Batch {
    let mut body = Batch::default();
    let ink = rgb(0x17202a);
    oval(
        &mut body,
        Vec3::new(0., 0.106, 0.),
        Vec3::new(0.125, 0.069, 0.06),
        rgb(0xe1ded1),
    );
    oval(
        &mut body,
        Vec3::new(0.081, 0.15, 0.),
        Vec3::new(0.063, 0.068, 0.057),
        ink,
    );
    oval(
        &mut body,
        Vec3::new(0.112, 0.193, 0.),
        Vec3::new(0.051, 0.044, 0.044),
        ink,
    );
    for side in [-1., 1.] {
        let p = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(
            &mut body,
            p(-0.027, 0.139, 0.042),
            Vec3::new(0.107, 0.04, 0.023),
            rgb(0x1c3443),
        );
        oval(
            &mut body,
            p(0.002, 0.157, 0.053),
            Vec3::new(0.05, 0.026, 0.013),
            rgb(0xe5e5e0),
        );
        oval(
            &mut body,
            p(0.131, 0.201, 0.041),
            Vec3::splat(0.006),
            rgb(0x080808),
        );
        body.face(
            [
                p(0.149, 0.191, 0.02),
                p(0.148, 0.205, 0.),
                p(0.207, 0.184, 0.),
            ],
            ink,
        );
        body.face(
            [
                p(-0.092, 0.135, 0.),
                p(-0.087, 0.14, 0.044),
                p(-0.314, 0.09, 0.022),
                p(-0.331, 0.089, 0.),
            ],
            rgb(0x193b3e),
        );
        body.solid(p(0., 0.032, 0.024), Vec3::new(0.009, 0.07, 0.009), ink);
        body.solid(p(0.012, 0.004, 0.024), Vec3::new(0.04, 0.008, 0.009), ink);
    }
    body
}

fn wing(side: f32) -> Mesh {
    let mut wing = Batch::default();
    let p = |x, z| Vec3::new(x, 0., z * side);
    wing.face(
        [p(-0.109, 0.), p(0.065, 0.), p(0.04, 0.137), p(-0.09, 0.18)],
        rgb(0xc9c9c4),
    );
    for i in 0..7 {
        let x = 0.063 - i as f32 * 0.025;
        let z = 0.255 + 0.08 * (i as f32 * 0.51).sin();
        wing.face(
            [
                p(x, 0.124),
                p(x - 0.058, z),
                p(x - 0.078, z - 0.006),
                p(x - 0.035, 0.124),
            ],
            rgb(0x1c3042),
        );
    }
    wing.finish()
}

#[derive(Component)]
pub(in crate::training::m01) struct Wing(f32);

const EDGES: [Vec2; 6] = [
    Vec2::new(1771., -2365.),
    Vec2::new(1741., -2376.),
    Vec2::new(1811., -2365.),
    Vec2::new(2140., -2210.),
    Vec2::new(2083., -2214.),
    Vec2::new(2218., -2225.),
];

pub(super) fn spawn(
    world: &Landscape,
    grid: &TerrainGrid,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let body = meshes.add(model().finish());
    let wings = [-1., 1.].map(|side| (side, meshes.add(wing(side))));
    let plumage = materials.add(StandardMaterial {
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.66,
        ..default()
    });
    let mut occupied = Vec::new();
    for target in EDGES {
        let Some(bird) = route(world, grid, target, &occupied) else {
            continue;
        };
        occupied.extend(bird.seats.map(|(p, _)| p));
        commands
            .spawn((
                Name::new("Magpie"),
                Mesh3d(body.clone()),
                MeshMaterial3d(plumage.clone()),
                Visibility::Hidden,
                bird,
            ))
            .with_children(|p| {
                for (sign, mesh) in &wings {
                    p.spawn((
                        Wing(*sign),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(plumage.clone()),
                        Visibility::Hidden,
                    ));
                }
            });
    }
}

#[allow(clippy::type_complexity)]
pub(in crate::training::m01) fn update(
    weather: Res<Weather>,
    squad: Res<super::super::Squad>,
    camera: Single<&Transform, With<MapCamera>>,
    mut birds: Query<(&mut Magpie, &mut Transform, &mut Visibility, &Children), Without<MapCamera>>,
    mut wings: Query<
        (&Wing, &mut Transform, &mut Visibility),
        (Without<MapCamera>, Without<Magpie>),
    >,
) {
    let sample = weather.sample();
    for (mut bird, mut transform, mut visible, children) in &mut birds {
        let threatened = |p: Vec3| {
            squad
                .actors()
                .any(|actor| actor.position.xz().distance_squared(p.xz()) < 5.5 * 5.5)
        };
        let alarm = threatened(bird.seats[bird.current].0);
        let clear = !threatened(bird.seats[1 - bird.current].0);
        let t = bird.advance(weather.elapsed, alarm, clear);
        let [a, b] = [bird.current, 1 - bird.current].map(|j| {
            let (anchor, weight) = bird.seats[j];
            anchor + perch_offset(anchor, weight, &weather)
        });
        if sample.daylight() < 0.18
            || sample.wind().length() > 13.
            || sample.precipitation().0 > 0.72
            || camera.translation.distance_squared(a) > 95. * 95.
        {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        }
        visible.set_if_neq(Visibility::Visible);
        let clock = weather.elapsed as f32;
        let heading = (b - a).xz();
        let yaw = (-heading.y).atan2(heading.x);
        let (position, rotation) = if let Some(t) = t {
            (
                flight(a, b, t),
                Quat::from_rotation_y(yaw) * Quat::from_rotation_z((0.5 - t) * 0.76),
            )
        } else {
            (
                a,
                Quat::from_rotation_y(yaw + 0.22 * (clock * 1.44 + a.x).sin()),
            )
        };
        transform.set_if_neq(Transform::from_translation(position).with_rotation(rotation));
        for child in children {
            if let Ok((wing, mut pose, mut shown)) = wings.get_mut(*child) {
                if t.is_some() {
                    shown.set_if_neq(Visibility::Inherited);
                    pose.set_if_neq(
                        Transform::from_xyz(0., 0.145, wing.0 * 0.035).with_rotation(
                            Quat::from_rotation_x(wing.0 * (clock * 28.).sin() * 0.99),
                        ),
                    );
                } else {
                    shown.set_if_neq(Visibility::Hidden);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode};
    use super::*;

    #[test]
    fn real_forks_are_available_near_hq_and_in_the_village() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let mut occupied = Vec::new();
        for zone in EDGES.chunks(3) {
            let mut found = 0;
            for target in zone {
                let Some(bird) = route(world, &grid, *target, &occupied) else {
                    continue;
                };
                for (p, weight) in bird.seats {
                    assert!(!occupied.contains(&p));
                    assert!(weight > 0. && p.y > player::surface(&grid, p).unwrap());
                    occupied.push(p);
                }
                assert!(bird.seats[0].0.distance(bird.seats[1].0) > 8.);
                found += 1;
            }
            assert!(found > 0);
        }
    }

    #[test]
    fn birds_wait_for_a_safe_branch_and_freeze_during_pause() {
        let mut bird = Magpie::new([(Vec3::ZERO, 0.), (Vec3::X * 12., 0.)]);
        assert_eq!(bird.advance(1., true, false), None);
        assert_eq!(bird.advance(2., true, true), Some(0.));
        let t = bird.advance(2.5, true, true).unwrap();
        assert_eq!(bird.advance(2.5, false, false), Some(t));
        assert_eq!(bird.advance(6., false, true), None);
        assert_eq!(bird.current, 1);
        assert_eq!(bird.advance(0., false, true), None);
        assert_eq!(bird.current, 0);
    }
}

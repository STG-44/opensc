//! A small, fictional independent filling station on the eastern approach.
//! The south side faces the through road. All coordinates are in metres.
use super::*;
use landing::beam;

pub(super) const HALF: Vec2 = Vec2::new(4.9, 0.86);
const OFFSET: f32 = 10.;
const HEIGHT: f32 = 5.47;

pub(super) fn sites(world: &Landscape) -> impl Iterator<Item = &Building> {
    world
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::FillingStation)
}

pub(super) fn island(b: &Building) -> Vec2 {
    Vec2::new(b.base.x, -b.base.z - OFFSET)
}

// Each entrance crosses the carriageway edge, ending at its centreline.
// Check both corners, so the apron never finishes in a wedge of grass.
fn drive(roads: &[Road], p: Vec2, side: f32) -> Option<[Vec2; 4]> {
    let near = p + Vec2::new(side * 9., -4.);
    let x = Vec2::X * 3.38;
    let join = |start: Vec2| {
        roads
            .iter()
            .filter(|road| matches!(road.surface, Surface::Asphalt))
            .flat_map(|road| road.points.windows(2))
            .filter_map(|pair| {
                let t = (start.x - pair[0].x) / (pair[1].x - pair[0].x);
                (0.0..=1.).contains(&t).then(|| pair[0].lerp(pair[1], t))
            })
            .filter(|end| (3.4..22.).contains(&(start.y - end.y)))
            .max_by(|a, b| a.y.total_cmp(&b.y))
    };
    Some([near - x, join(near - x)?, join(near + x)?, near + x])
}

pub(super) fn prepare(world: &mut Landscape, grid: &mut TerrainGrid) -> Result<(), &'static str> {
    for i in 0..world.buildings.len() {
        let b = &world.buildings[i];
        if b.kind != Kind::FillingStation {
            continue;
        }
        let p = island(b);
        if p.min_element() < 24. || p.max_element() > SIZE - 24. {
            return Err("filling station apron outside survey");
        }
        if [-1., 1.]
            .iter()
            .any(|&s| drive(&world.roads, p, s).is_none())
        {
            return Err("station needs two entrances on the through road");
        }
        // Flatten just the pump bed, blending it back into the existing slope.
        let cell = (p / 4.).as_ivec2();
        for row in cell.y - 3..=cell.y + 3 {
            for col in cell.x - 4..=cell.x + 4 {
                let d = (Vec2::new(col as f32, row as f32) * 4. - p).abs();
                let gap = (d - Vec2::new(8., 4.)).max(Vec2::ZERO).length();
                let sample = &mut grid.heights[row as usize * grid.config.width + col as usize];
                *sample = sample.lerp(
                    b.base.y / WORLD_SCALE,
                    1. - crate::environment::smooth(0., 8., gap),
                );
            }
        }
        world.add_bounds(p, HALF);
    }
    Ok(())
}

pub(super) fn paving(
    world: &Landscape,
    mut patch: impl FnMut(Ground, [Vec2; 4], Vec3, f32, roads::Band),
) {
    for b in sites(world) {
        let p = island(b);
        let at = |x, y| p + Vec2::new(x, y);
        patch(
            Ground::Stone,
            [at(-13., -4.), at(13., -4.), at(13., 13.), at(-13., 13.)],
            rgb(0x706c67),
            0.023,
            roads::Band::Slabs(Vec2::X),
        );
        for side in [-1., 1.] {
            // Dark runs on the forecourt in the wheel paths, joint lines
            // remain continuous with the lighter concrete between them.
            for y in [1.89, 3.39] {
                let north = side * y;
                patch(
                    Ground::Stone,
                    [
                        at(-8., north - 0.23),
                        at(8., north - 0.23),
                        at(8., north + 0.23),
                        at(-8., north + 0.23),
                    ],
                    rgb(0x615e59),
                    0.032,
                    roads::Band::Slabs(Vec2::X),
                );
            }
            patch(
                Ground::Asphalt,
                drive(&world.roads, p, side).expect("validated station driveway"),
                rgb(0x504d49),
                0.025,
                roads::Band::Lane,
            );
        }
    }
}

fn bed(b: &Building) -> Vec3 {
    b.base + Vec3::Z * OFFSET
}

pub(super) fn canopy(b: &Building) -> [Vec3; 4] {
    let o = bed(b) + Vec3::Y * HEIGHT;
    let x = Vec3::X * 6.85;
    let z = Vec3::Z * 3.48;
    [o - x + z, o + x + z, o + x - z, o - x - z]
}

fn pump(batch: &mut Batch, foot: Vec3, side: f32) {
    let shell = rgb(0x9f3425);
    let ivory = rgb(0xece1c7);
    let rubber = rgb(0x222629);
    let paint = if side > 0. {
        rgb(0xe7b347)
    } else {
        rgb(0x436154)
    };
    batch.solid(foot + Vec3::Y * 0.08, Vec3::new(0.97, 0.16, 0.63), rubber);
    batch.solid(foot + Vec3::Y * 0.97, Vec3::new(0.86, 1.75, 0.52), shell);
    batch.solid(foot + Vec3::Y * 1.88, Vec3::new(0.9, 0.12, 0.55), ivory);
    for z in [-1_f32, 1.] {
        let at = |x, y, d: f32| foot + Vec3::new(x, y, z * d);
        batch.solid(at(0., 0.68, 0.264), Vec3::new(0.71, 0.99, 0.027), paint);
        batch.solid(at(0., 1.48, 0.271), Vec3::new(0.75, 0.59, 0.04), ivory);
        for y in [1.4, 1.59] {
            batch.solid(at(0., y, 0.295), Vec3::new(0.48, 0.123, 0.014), rubber);
            for j in -2..=2 {
                batch.solid(
                    at(j as f32 * 0.09, y, 0.307),
                    Vec3::new(0.07, 0.09, 0.011),
                    ivory,
                );
            }
        }
        batch.solid(at(0., 0.86, 0.285), Vec3::new(0.52, 0.16, 0.03), ivory);
    }
    // Hose in its cradle, with a bowed return below the handpiece.
    let at = |x, y| foot + Vec3::new(side * x, y, 0.);
    let mut prev = at(0.39, 1.74);
    for j in 0..=18 {
        let t = j as f32 / 18.;
        let next = at(
            0.65 + 0.21 * (std::f32::consts::PI * t).cos(),
            1.74 * (1. - t) + 1.03 * t - 1.14 * 4. * t * (1. - t),
        );
        beam(batch, prev, next, 0.043, 0.043, rubber);
        prev = next;
    }
    beam(batch, at(0.46, 0.96), at(0.58, 1.32), 0.091, 0.093, paint);
    beam(
        batch,
        at(0.58, 1.32),
        at(0.38, 1.48),
        0.056,
        0.056,
        rgb(0x898882),
    );
}

pub(super) fn draw(
    world: &Landscape,
    batch: &mut Batch,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut lights = Batch::default();
    let cream = rgb(0xd9d6c5);
    let oxblood = rgb(0x842b23);
    for b in sites(world) {
        let p = bed(b);
        batch.solid(
            p + Vec3::Y * 0.097,
            Vec3::new(HALF.x * 2., 0.19, HALF.y * 2.),
            rgb(0x92887a),
        );
        let roof = p + Vec3::Y * HEIGHT;
        for (y, h, margin, color) in [
            (-0.625, 0.15, 0., cream),
            (-0.32, 0.47, 0., oxblood),
            (-0.13, 0.055, 0.025, rgb(0xe1a942)),
            (-0.045, 0.09, 0., rgb(0x494a43)),
        ] {
            batch.solid(
                roof + Vec3::Y * y,
                Vec3::new(13.7 + margin, h, 6.96 + margin),
                color,
            );
        }
        for side in [-1., 1.] {
            let post = p + Vec3::X * (side * 1.83);
            batch.solid(post + Vec3::Y * 2.5, Vec3::new(0.36, 4.76, 0.36), cream);
            batch.solid(post + Vec3::Y * 0.54, Vec3::new(0.46, 0.72, 0.46), oxblood);
            pump(batch, p + Vec3::new(side * 3.34, 0.19, 0.), side);
            for z in [-1., 1.] {
                let guard = p + Vec3::new(side * 4.63, 0.19, z * 0.57);
                batch.solid(guard + Vec3::Y * 0.36, Vec3::new(0.12, 0.72, 0.12), oxblood);
                batch.solid(
                    guard + Vec3::Y * 0.57,
                    Vec3::new(0.125, 0.135, 0.125),
                    cream,
                );
                let lamp = roof + Vec3::new(side * 3.1, -0.73, z * 1.78);
                lights.solid(lamp, Vec3::new(2.36, 0.078, 0.28), Vec3::ONE);
            }
            commands.spawn((
                Name::new("Filling station canopy light"),
                OutdoorLamp(42_000.),
                PointLight {
                    color: Color::srgb(1., 0.90, 0.70),
                    intensity: 0.,
                    range: 10.,
                    ..default()
                },
                Transform::from_translation(roof + Vec3::new(side * 3.1, -0.98, 0.)),
            ));
        }
    }
    if !lights.positions.is_empty() {
        commands.spawn((
            Name::new("Canopy tubes"),
            Glazing::Lamp,
            Mesh3d(meshes.add(lights.finish())),
            MeshMaterial3d(materials.add(StandardMaterial::default())),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    #[test]
    fn kiosk_has_two_open_drives_a_solid_island_and_a_dry_pump_bay() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let nav = navigation::World::blockout(&grid, &site, 1.8);
        let footing = Footing::new(&site);
        assert_eq!(sites(world).count(), 1);
        let station = sites(world).next().unwrap();
        let p = island(station);
        let at = |xy| ground(&grid, xy);
        let entry = at(p + Vec2::Y * 6.1);
        assert!(world.blocked(at(p), at(p)));
        let [a, b, c, d] = canopy(station);
        let cover = site.shelter_triangles();
        assert!(cover.contains(&[a, b, c]) && cover.contains(&[a, c, d]));
        assert!(drive(&[], p, 1.).is_none());
        for s in [-1., 1.] {
            let [a, b, c, d] = drive(&world.roads, p, s).unwrap();
            let lane = at((b + c) * 0.5);
            let apron = at((a + d) * 0.5);
            let turn = at(p + Vec2::new(s * 9., 3.5));
            assert!(nav.clear(lane, apron) && nav.clear(apron, turn) && nav.clear(turn, entry));
            assert_eq!(footing.at(&site, lane, 0., 0.), Ground::Asphalt);
            assert_eq!(footing.at(&site, turn, 0., 0.), Ground::Stone);
            assert!(nav.clear(
                at(p + Vec2::new(-9., s * 2.8)),
                at(p + Vec2::new(9., s * 2.8))
            ));
            let pump = at(p + Vec2::X * (s * 3.34));
            assert!((pump.y - station.base.y).abs() < 0.01);
            assert!(world.blocked(pump, pump));
        }
    }
}

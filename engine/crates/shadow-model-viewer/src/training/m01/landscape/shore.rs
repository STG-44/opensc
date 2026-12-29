//! The exposed gravel follows both triangles of each shoreline cell.
//! Only the waterfront approach carries individual stones and reed beds.
use super::*;

pub(super) const LIFT: f32 = 0.012;
pub(super) const BAND: f32 = 0.32;

pub(super) fn wet_colour() -> Vec3 {
    rgb(0x60543d)
}

// Clip to the variable high-water mark. Interpolate the mark on edges
// shared by adjacent cells, including the diagonal, to avoid cracks.
pub(super) fn gravel(bank: &mut Batch, corners: [Vec3; 4], level: f32) {
    let distances = corners.map(|p| {
        let id = p.x.to_bits() ^ p.z.to_bits().rotate_left(13);
        level + BAND * (0.52 + 0.48 * unit(id)) - p.y
    });
    for tri in [[0, 1, 2], [0, 2, 3]] {
        let mut points = [Vec3::ZERO; 4];
        let mut len = 0;
        let mut prev = tri[2];
        for i in tri {
            let (a, b) = (distances[prev], distances[i]);
            if a * b < 0. {
                points[len] = corners[prev].lerp(corners[i], a / (a - b));
                len += 1;
            }
            if b >= 0. {
                points[len] = corners[i];
                len += 1;
            }
            prev = i;
        }
        for i in 2..len {
            let face = [points[0], points[i - 1], points[i]];
            if face.iter().all(|p| p.y < level - LIFT)
                || (face[1] - face[0]).cross(face[2] - face[0]).y < 1e-6
            {
                continue;
            }
            let start = bank.colors.len();
            bank.face(face.map(|p| p + Vec3::Y * LIFT), Vec3::ONE);
            for (p, c) in face.into_iter().zip(&mut bank.colors[start..]) {
                let dry = ((p.y - level) / BAND).clamp(-0.45, 1.);
                let color = wet_colour().lerp(rgb(0x9e8a68), dry);
                *c = color.max(Vec3::splat(0.024)).extend(1.).to_array();
            }
        }
    }
}

#[derive(Default)]
struct Reeds {
    mesh: Batch,
    bend: Vec<[f32; 2]>,
}

impl Reeds {
    // Short, bent blades grow in patches along the last stretch of the
    // approach. Reuse the shoreline vegetation batch and wind weights.
    fn tuft(&mut self, foot: Vec3, seed: u32) {
        let size = 0.14 + unit(seed ^ 16) * 0.21;
        let tint = rgb(0x515e2d).lerp(rgb(0x9e873b), unit(seed ^ 453));
        for i in 0..13 {
            let id = hash(seed ^ i);
            let (s, c) = (i as f32 * 2.4).sin_cos();
            let out = Vec3::new(s, 0., c);
            let across = Vec3::new(c, 0., -s) * (0.009 + unit(id) * 0.012);
            let start = foot + out * unit(id ^ 57) * 0.083 - Vec3::Y * 0.024;
            let rise = Vec3::Y * size * (0.54 + unit(id ^ 32) * 0.58);
            let mid = start + rise * 0.68 + out * 0.042;
            let tip = start + rise + out * (size * unit(id ^ 138) * 0.83);
            let color = tint * (0.75 + unit(id ^ 82) * 0.52);
            self.mesh.face(
                [start - across, start + across, mid + across, mid - across],
                color * 0.57,
            );
            self.mesh.face([mid - across, mid + across, tip], color);
            let flex = [size * 0.1, 0.005];
            self.bend.extend([
                [0.; 2],
                [0.; 2],
                flex,
                flex,
                flex,
                flex,
                [size * 0.32, 0.015],
            ]);
        }
    }

    fn blade(&mut self, root: Vec3, seed: u32) {
        let (s, c) = (unit(seed ^ 11) * std::f32::consts::TAU).sin_cos();
        let direction = Vec3::new(s, 0., c);
        let h = 0.41 + unit(seed ^ 23) * 0.86;
        let dry = unit(seed ^ 87);
        let color = rgb(0x596134).lerp(rgb(0xb09957), dry) * (0.62 + unit(seed ^ 37) * 0.44);
        let across = Vec3::new(c, 0., -s) * (0.016 + 0.013 * unit(seed ^ 53));
        let start = root - Vec3::Y * 0.036;
        let mid = root + Vec3::Y * (h * 0.60) + direction * 0.068;
        let tip = root + Vec3::Y * h + direction * (0.1 + 0.38 * unit(seed ^ 17));
        self.mesh.face(
            [start - across, start + across, mid + across, mid - across],
            color * 0.74,
        );
        let flex = [0.10 * h, 0.008];
        self.bend.extend([[0.; 2], [0.; 2], flex, flex]);
        self.mesh.face([mid - across, mid + across, tip], color);
        self.bend.extend([flex, flex, [0.36 * h, 0.029]]);
        if seed.is_multiple_of(7) {
            let stalk = root + Vec3::Y * (h + 0.11) + direction * 0.087;
            let w = across * 0.43;
            self.mesh
                .face([start - w, start + w, stalk + w, stalk - w], rgb(0x877440));
            let nod = [0.29 * h, 0.012];
            self.bend.extend([[0.; 2], [0.; 2], nod, nod]);
            let head = stalk + Vec3::Y * 0.167 + direction * 0.018;
            for w in [across, direction * 0.023] {
                self.mesh
                    .face([stalk - w, stalk + w, head + w, head - w], rgb(0x54321b));
                self.bend.extend([nod; 4]);
            }
        }
    }
}

fn detail(grid: &TerrainGrid, water: f32) -> (Batch, Reeds) {
    let mut rock = Batch::default();
    let mut reeds = Reeds::default();
    for id in 0..14500 {
        let centre = Vec2::new(1660. + unit(id) * 225., 2310. + unit(id ^ 0x4567) * 155.);
        if (ground(grid, centre).y - water).abs() > 0.36 {
            continue;
        }
        let cluster =
            (centre.x * 0.35 + centre.y * 0.21).sin() + (centre.x * 0.12 - centre.y * 0.53).cos();
        let grass = cluster > -0.4 && unit(id ^ 12) > 0.31;
        let count = if grass { 23 } else { 9 };
        for i in 0..count {
            let seed = hash(id * 32 + i);
            let p = centre
                + (Vec2::new(unit(seed), unit(seed ^ 83)) - 0.5) * if grass { 1.28 } else { 1.93 };
            if (1758.4..1763.5).contains(&p.x) && (2387.4..2402.).contains(&p.y) {
                continue;
            }
            let foot = ground(grid, p);
            let height = foot.y - water;
            if grass && (-0.24..0.21).contains(&height) {
                reeds.blade(foot, seed);
            } else if !grass && (-0.085..0.36).contains(&height) {
                let r = if i == 0 {
                    0.15 + 0.38 * unit(seed ^ 41)
                } else {
                    0.04 + 0.14 * unit(seed ^ 41)
                };
                let tint = rgb(0x645d50).lerp(rgb(0xa09581), unit(seed ^ 78));
                rock.crown(
                    foot - Vec3::Y * r * 0.21,
                    r,
                    r * (0.55 + 0.46 * unit(seed ^ 4)),
                    tint * if height < 0.08 { 0.5 } else { 1. },
                    if i == 0 { 7 } else { 5 },
                    true,
                );
            }
        }
    }
    (rock, reeds)
}

fn margins(grid: &TerrainGrid, world: &Landscape, rock: &mut Batch, plants: &mut Reeds) {
    let mut id = 0;
    roads::visit(world, None, |_, [a, b, c, d], _, _, band| {
        if !matches!(band, roads::Band::Shoulder)
            || a.distance_squared(Vec2::new(1783., 2380.)) > 50. * 50.
        {
            return;
        }
        for i in 0..18 {
            id += 1;
            let seed = hash(id);
            let t = (i as f32 + unit(seed)) / 18.;
            let inner = a.lerp(b, t);
            let edge = d.lerp(c, t);
            let normal = (edge - inner).normalize_or_zero();
            let p = edge + normal * (unit(seed ^ 5) * 0.76 - 0.073);
            if p.x < 1778.55 || (p - Vec2::new(1786., 2384.)).length_squared() < 0.75 {
                continue;
            }
            let foot = ground(grid, p);
            if foot.y < world.water + 0.32 || world.blocked(foot, foot) {
                continue;
            }
            let density = 0.55 + 0.29 * (p.x * 2.26 + p.y * 1.8).sin();
            if unit(seed ^ 21) < density {
                plants.tuft(foot, seed);
            }
            let stone = ground(grid, inner.lerp(edge, unit(seed ^ 32)));
            let radius = 0.023 + unit(seed ^ 49) * 0.045;
            rock.crown(
                stone + Vec3::Y * 0.009,
                radius,
                radius * 0.83,
                rgb(0x87745e) * (0.58 + unit(seed ^ 347)),
                5,
                true,
            );
        }
    });
}

pub(super) fn spawn(
    grid: &TerrainGrid,
    world: &Landscape,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Finishes,
) {
    let (mut stones, mut reeds) = detail(grid, world.water);
    margins(grid, world, &mut stones, &mut reeds);
    commands.spawn((
        Name::new("Shoreline cobbles and roadside gravel"),
        Mesh3d(meshes.add(stones.textured(Finish::Track))),
        MeshMaterial3d(finishes.gravel.clone()),
        ExposedSurface::Draining,
    ));
    let blades = reeds
        .mesh
        .finish()
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.; 2]; reeds.bend.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, reeds.bend);
    commands.spawn((
        Name::new("Reed beds and verge grass"),
        Mesh3d(meshes.add(blades)),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.87,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        crate::environment::vegetation::Plant,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    #[test]
    fn reed_roots_stay_fixed_on_the_bank_outside_the_landing() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let level = site.landscape.as_ref().unwrap().water;
        let (rock, reeds) = detail(&grid, level);
        assert!(!rock.indices.is_empty());
        assert_eq!(reeds.mesh.positions.len(), reeds.bend.len());
        assert!(reeds.bend.iter().any(|w| w[0] > 0.2));
        assert!(reeds.mesh.positions.len() < 150_000);
        for (&pos, &flex) in reeds.mesh.positions.iter().zip(&reeds.bend) {
            if flex != [0., 0.] {
                continue;
            }
            let foot = Vec3::from_array(pos);
            assert!(
                !(1758.47..1763.43).contains(&foot.x) || !(2387.47..2401.93).contains(&-foot.z)
            );
            assert!((foot.y - level).abs() < 0.28);
            assert!((foot.y - player::surface(&grid, foot).unwrap()).abs() < 0.092);
        }
    }
}

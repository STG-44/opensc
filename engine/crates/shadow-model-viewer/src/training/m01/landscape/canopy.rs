//! Original metre-scaled woodland instances. Each form shares two meshes
//! across every nearby sector. Far trees stay in the inexpensive sector mesh.
use super::*;

#[derive(Default)]
pub(super) struct Surface {
    batch: Batch,
    uv: Vec<[f32; 2]>,
    bend: Vec<[f32; 2]>,
}

impl Surface {
    pub(super) fn finish(self) -> Mesh {
        self.batch
            .finish()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.bend)
    }

    pub(super) fn shrub(&mut self, at: Vec3, seed: u32) {
        self.clump(at, seed, 26, 1., Vec3::new(0.74, 0.81, 0.5));
    }

    fn clump(&mut self, at: Vec3, seed: u32, branches: u32, scale: f32, tint: Vec3) {
        for i in 0..branches {
            let id = seed.wrapping_mul(47).wrapping_add(i);
            let dir = direction(i as f32 * 2.4);
            let start = at + dir * unit(id) * 0.23;
            let height = scale * (0.36 + 0.75 * unit(id ^ 73));
            let end = start + dir * (0.88 * scale - height * 0.53) + Vec3::Y * height;
            let first = self.bend.len();
            self.spray(
                start,
                end,
                dir.cross(Vec3::Y) * (0.42 * scale),
                tint * (0.63 + unit(id ^ 33) * 0.64),
                Some(i % 4),
            );
            for w in &mut self.bend[first..] {
                w[0] = if w[1] > 0. { height * 0.12 } else { 0. };
            }
        }
    }

    fn limb(&mut self, foot: Vec3, tip: Vec3, base: f32, end: f32, sides: u32) {
        let axis = (tip - foot).normalize();
        let a = axis.any_orthonormal_vector();
        let b = axis.cross(a);
        let radial = |i: u32| {
            let (s, c) = (std::f32::consts::TAU * (i % sides) as f32 / sides as f32).sin_cos();
            a * c + b * s
        };
        let length = foot.distance(tip) * 6.;
        for i in 0..sides {
            let u = i as f32 / sides as f32;
            let v = (i + 1) as f32 / sides as f32;
            let l = radial(i);
            let r = radial(i + 1);
            self.batch.face(
                [
                    foot + l * base,
                    foot + r * base,
                    tip + r * end,
                    tip + l * end,
                ],
                Vec3::splat(0.8),
            );
            for y in [foot.y, foot.y, tip.y, tip.y] {
                self.bend.push([flex(y), 0.]);
            }
            self.uv.extend([[u, length], [v, length], [v, 0.], [u, 0.]]);
        }
    }

    // Two angled halves give each spray a spine, depth and a silhouette
    // even with the camera level with the branches.
    fn spray(&mut self, start: Vec3, end: Vec3, half_width: Vec3, tint: Vec3, swatch: Option<u32>) {
        let (uv, span) = match swatch {
            Some(i) => (
                Vec2::new((i % 2) as f32 * 0.5 + 0.007, (i / 2) as f32 * 0.5 + 0.025),
                Vec2::new(0.486, 0.41),
            ),
            None => (Vec2::splat(0.002), Vec2::splat(0.996)),
        };
        let fold = half_width.cross(end - start).normalize() * half_width.length() * 0.42;
        for i in [-1., 0.] {
            let edge = |x: f32| half_width * x - fold * x.abs();
            let (l, r) = (edge(i), edge(i + 1.));
            self.batch
                .face([start + l, start + r, end + r, end + l], tint);
            let tip = (end - start).length() * 0.066;
            self.bend.extend([
                [flex(start.y), 0.],
                [flex(start.y), 0.],
                [flex(end.y), tip],
                [flex(end.y), tip],
            ]);
            let u = (i + 1.) * 0.5;
            self.uv.extend(
                [[u, 1.], [u + 0.5, 1.], [u + 0.5, 0.], [u, 0.]]
                    .map(|p| (uv + Vec2::from_array(p) * span).to_array()),
            );
        }
    }
}

// Restrict small ground details to the playable arrival and village views.
// Clearance follows the same roads, yards and parking outlines as footsteps.
pub(super) fn understory(
    site: &Blockout,
    world: &Landscape,
    grid: &TerrainGrid,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    leaves: &Handle<StandardMaterial>,
) {
    let footing = Footing::new(site);
    for centre in [Vec2::new(1772., 2380.), Vec2::new(2140., 2214.)] {
        let mut clumps = Surface::default();
        for tree in world.woods.iter().flatten() {
            let p = Vec2::new(tree.foot.x, -tree.foot.z);
            if centre.distance_squared(p) > 108. * 108. || unit(tree.form ^ 32) > 0.49 {
                continue;
            }
            let tint = match tree.form % 3 {
                0 => Vec3::new(0.95, 0.55, 0.23),
                1 => Vec3::new(0.52, 0.74, 0.37),
                _ => Vec3::new(0.69, 0.73, 0.26),
            };
            for j in 0..5 {
                let id = hash(tree.form ^ j);
                let at = p + direction(unit(id) * std::f32::consts::TAU).xz()
                    * (0.73 + unit(id ^ 282) * 1.63);
                let foot = ground(grid, at);
                if world.blocked(foot, foot)
                    || foot.y < world.water + 0.24
                    || footing.at(site, foot, 0., 0.) != Ground::Grass
                {
                    continue;
                }
                let scale = if j == 0 {
                    1.37
                } else {
                    0.29 + unit(id ^ 737) * 0.72
                };
                clumps.clump(foot - Vec3::Y * 0.10, id, 10, scale, tint);
            }
        }
        if !clumps.uv.is_empty() {
            commands.spawn((
                Name::new("Forest understory"),
                Mesh3d(meshes.add(clumps.finish())),
                MeshMaterial3d(leaves.clone()),
                crate::environment::vegetation::Plant,
            ));
        }
    }
}

fn flex(y: f32) -> f32 {
    0.055 * y.clamp(0., 1.12).powi(2)
}

fn direction(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0., s)
}

// Mixed stands follow a pair of continuous noise fields, independent of
// render sectors. Do not change any trunk position or collision footprint.
fn field(p: Vec2, seed: u32) -> f32 {
    let corner = p.floor().as_ivec2();
    let t = p - p.floor();
    let t = t * t * (Vec2::splat(3.) - t * 2.);
    let row = |y| {
        let at = |x| unit(seed ^ hash((corner.x + x) as u32) ^ hash((corner.y + y) as u32 ^ 7921));
        at(0) * (1. - t.x) + at(1) * t.x
    };
    row(0) * (1. - t.y) + row(1) * t.y
}

pub(super) fn variety(p: Vec2, above_water: f32, id: u32) -> usize {
    let stand = field(p / 82., 403) * 0.61 + field(p / 34., 517) * 0.39;
    let moisture = (1. - above_water / 34.).clamp(0., 1.);
    let broad = (0.28 + (stand - 0.5) * 1.7 + moisture * 0.32).clamp(0.06, 0.91);
    let choice = hash(id ^ 0x6811);
    if unit(id ^ 263) < broad {
        let local = (field(p / 44., 306) * 4.).floor() as usize % 4;
        let hue = if unit(id ^ 35) < 0.54 {
            local
        } else {
            (choice as usize / 3) % 4
        };
        hue * 3 + choice as usize % 3
    } else if unit(id ^ 627) < field(p / 59., 211) * 0.6 {
        20 + choice as usize % 4
    } else {
        12 + choice as usize % 8
    }
}

impl Tree {
    pub(super) fn spread(&self) -> f32 {
        let shape = match self.variety % 3 {
            0 => 0.84,
            1 => 1.08,
            _ => 1.,
        };
        shape * (0.85 + unit(self.form ^ 52) * 0.35)
    }

    pub(super) fn pose(&self) -> Transform {
        let spread = self.height * self.spread();
        Transform::from_translation(self.foot)
            .with_rotation(Quat::from_rotation_y(
                unit(self.form) * std::f32::consts::TAU,
            ))
            .with_scale(Vec3::new(spread, self.height, spread))
    }
}

fn axis_at(seed: u32, y: f32) -> Vec3 {
    let lean =
        direction(unit(seed ^ 711) * std::f32::consts::TAU) * (0.012 + 0.064 * unit(seed ^ 56));
    Vec3::Y * y + lean * y.max(0.) * (0.88 + 0.22 * (y * 8.).sin())
}

// An exposed low fork below the leafy crown provides a real landing point.
fn fork(seed: u32) -> [Vec3; 3] {
    let root = axis_at(seed, 0.13);
    let arm = direction(unit(seed ^ 0x90a1) * std::f32::consts::TAU);
    let elbow = root + arm * 0.092 + Vec3::Y * 0.038;
    [root, elbow, elbow + arm * 0.071 + Vec3::Y * 0.003]
}

impl Tree {
    pub(super) fn perch(&self) -> (Vec3, f32) {
        let [_, a, b] = fork(self.variety as u32 * 4123);
        let seat = a.lerp(b, 0.64);
        (
            self.pose().transform_point(seat + Vec3::Y * 0.0022),
            flex(seat.y) * self.height,
        )
    }
}

// A crooked stem is split into short sections, so sway does not separate
// the branch junctions from a straight line between the root and treetop.
fn stem(wood: &mut Surface, seed: u32, top: f32, thickness: f32) -> impl Fn(f32) -> Vec3 + use<> {
    let axis = move |y| axis_at(seed, y);
    for i in 0..9 {
        let ring = |k: u32| {
            let f = k as f32 / 9.;
            (
                axis(-0.076 + (top + 0.076) * f),
                thickness * (1. - f * 0.91),
            )
        };
        let (a, r) = ring(i);
        let (b, s) = ring(i + 1);
        wood.limb(a, b, r, s, 9);
    }
    axis
}

fn deciduous(seed: u32, tint: Vec3) -> (Surface, Surface) {
    let (mut wood, mut leaves) = (Surface::default(), Surface::default());
    let axis = stem(&mut wood, seed, 0.90, 0.014 + unit(seed ^ 10) * 0.009);
    let [a, b, c] = fork(seed);
    wood.limb(a, b, 0.006, 0.003, 6);
    wood.limb(b, c, 0.003, 0.0015, 5);
    let first = 0.18 + 0.21 * unit(seed ^ 72);
    let arms = 12 + hash(seed ^ 64) % 6;
    let spread = 0.14 + unit(seed ^ 1) * 0.08;
    let lean = direction(unit(seed ^ 77) * 6.) * 0.045;
    let density = 0.56 + unit(seed ^ 370) * 0.44;
    for i in 0..arms {
        let id = seed + i * 197;
        let t = i as f32 / arms as f32;
        let y = first + t * (0.803 - first) + unit(id) * 0.029;
        let at = axis(y);
        let angle = i as f32 * 2.4 + unit(id ^ 25) * 1.19;
        let radius = spread * (1. - 0.78 * t * t) * (0.67 + 0.57 * unit(id ^ 14));
        let knee =
            at + direction(angle) * radius * 0.54 + Vec3::Y * (0.032 + unit(id ^ 76) * 0.068);
        let fork = knee
            + direction(angle + unit(id ^ 6) - 0.5) * radius * 0.46
            + Vec3::Y * (0.042 + 0.055 * unit(id ^ 38))
            + lean;
        wood.limb(at, knee, 0.008 - 0.005 * t, 0.0045, 6);
        wood.limb(knee, fork, 0.0045, 0.0024, 5);
        for j in 0..3 {
            let az = angle + (j as f32 - 1.) * 1.17;
            let tip = fork
                + direction(az) * (0.067 - 0.03 * t)
                + Vec3::Y * (0.005 + 0.035 * unit(id + j));
            wood.limb(fork, tip, 0.0025, 0.0008, 4);
            for k in 0..3 {
                let key = id + 13 * j + k;
                if i + 1 < arms && unit(key ^ 891) > density {
                    continue;
                }
                let dir = direction(az + (k as f32 - 1.) * 1.34);
                let start = if k == 1 { fork } else { tip };
                let rise = 0.018 + 0.122 * unit(key ^ 88);
                let end = start + dir * (0.085 + unit(key ^ 57) * 0.062) + Vec3::Y * rise;
                let across = dir.cross(Vec3::Y) * (0.067 + 0.043 * unit(key ^ 6));
                let color = tint * (0.53 + 0.46 * t + 0.44 * unit(key ^ 40));
                leaves.spray(start, end, across, color, Some(hash(key) % 4));
            }
        }
    }
    (wood, leaves)
}

fn evergreen(seed: u32, pine: bool) -> (Surface, Surface) {
    let (mut wood, mut leaves) = (Surface::default(), Surface::default());
    let axis = stem(&mut wood, seed, 1., 0.013 + 0.005 * unit(seed ^ 243));
    let bottom = if pine {
        0.41 + 0.24 * unit(seed ^ 43)
    } else {
        0.085 + 0.22 * unit(seed ^ 42)
    };
    let tint = if pine {
        Vec3::new(0.97, 1.05, 0.87)
    } else {
        Vec3::new(0.54, 0.8, 0.84)
    };
    let tint = tint
        * Vec3::new(
            0.76 + unit(seed ^ 67) * 0.45,
            0.83 + unit(seed ^ 86) * 0.34,
            0.7 + unit(seed ^ 71) * 0.54,
        );
    let breadth = 0.16 + unit(seed ^ 32) * 0.062;
    let layers = if pine { 11 } else { 16 };
    for i in 0..layers {
        let t = i as f32 / layers as f32;
        let y = bottom + t * (0.98 - bottom);
        let radius = if pine {
            breadth * (1. - 0.84 * t * t)
        } else {
            breadth * (1. - 0.88 * t)
        };
        for j in 0..8 {
            let id = seed + i * 113 + j;
            if unit(id ^ 51) < 0.11 && i + 2 < layers {
                continue;
            }
            let dir = direction(
                j as f32 * std::f32::consts::FRAC_PI_4 + i as f32 * 2.4 + unit(id) * 0.61,
            );
            let start = axis(y + 0.048 * unit(id ^ 6));
            let d = radius * (0.69 + 0.5 * unit(id ^ 39));
            let rise = if pine { 0.027 } else { -0.068 + 0.104 * t };
            let end = start + dir * d + Vec3::Y * (rise + unit(id ^ 48) * 0.067);
            let width = dir.cross(Vec3::Y) * d * (0.41 + 0.25 * unit(id ^ 124));
            let color = tint * (0.58 + 0.59 * t + 0.29 * unit(id ^ 8));
            leaves.spray(start, end, width, color, None);
            if i < 10 && j % 2 == 0 {
                wood.limb(start, start.lerp(end, 0.81), 0.0034, 0.0006, 4);
            }
        }
    }
    (wood, leaves)
}

struct Model {
    wood: Handle<Mesh>,
    crown: Handle<Mesh>,
    foliage: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub(in crate::training::m01) struct Models {
    forms: Vec<Model>,
    bark: Handle<StandardMaterial>,
}

fn form(i: u32) -> (Mesh, Mesh) {
    let seed = i * 4123;
    let (wood, crown) = if i < 12 {
        let tint = [
            Vec3::new(1.43, 0.66, 0.3),
            Vec3::new(0.81, 0.93, 0.63),
            Vec3::new(1.59, 0.39, 0.13),
            Vec3::new(1.36, 0.97, 0.35),
        ][i as usize / 3];
        deciduous(seed, tint)
    } else {
        evergreen(seed, i >= 20)
    };
    (wood.finish(), crown.finish())
}

impl Models {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &Finishes) -> Self {
        // Direct scope tasks return in spawn order. Tree variety, perch
        // positions and the distant silhouettes all use that same index.
        let parts = bevy::tasks::ComputeTaskPool::get().scope(|scope| {
            for i in 0..24 {
                scope.spawn(async move { form(i) });
            }
        });
        let forms = parts
            .into_iter()
            .enumerate()
            .map(|(i, (wood, crown))| Model {
                wood: meshes.add(wood),
                crown: meshes.add(crown),
                foliage: if i < 12 {
                    materials.leaves.clone()
                } else {
                    materials.needles.clone()
                },
            })
            .collect();
        Self {
            forms,
            bark: materials.bark.clone(),
        }
    }

    pub(super) fn spawn(
        &self,
        tree: &Tree,
        parent: Entity,
        commands: &mut Commands,
    ) -> [Entity; 2] {
        let model = &self.forms[tree.variety];
        let transform = tree.pose();
        [(&model.wood, &self.bark), (&model.crown, &model.foliage)].map(|(mesh, material)| {
            commands
                .spawn((
                    ChildOf(parent),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    transform,
                    crate::environment::vegetation::Plant,
                ))
                .id()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_models_keep_the_seed_and_material_of_each_variety() {
        bevy::tasks::ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let finishes = Finishes {
            leaves: materials.add(StandardMaterial::default()),
            needles: materials.add(StandardMaterial::default()),
            ..default()
        };
        let models = Models::new(&mut meshes, &finishes);
        assert_eq!(models.forms.len(), 24);
        for (i, model) in models.forms.iter().enumerate() {
            let (wood, crown) = form(i as u32);
            assert_eq!(meshes.get(&model.wood), Some(&wood));
            assert_eq!(meshes.get(&model.crown), Some(&crown));
            let expected = if i < 12 {
                &finishes.leaves
            } else {
                &finishes.needles
            };
            assert_eq!(&model.foliage, expected);
        }
    }

    #[test]
    fn mixed_stands_are_reproducible_and_cover_all_shapes() {
        let mut seen = [0; 24];
        for id in 0..2048u32 {
            let p = Vec2::new((id % 64) as f32, (id / 64) as f32) * 11.;
            let v = variety(p, 5., id);
            assert_eq!(v, variety(p, 5., id));
            if variety(p, 100., id) < 12 {
                assert!(v < 12);
            }
            seen[v] += 1;
        }
        assert!(seen.iter().all(|n| *n > 0));
        assert_eq!(flex(-0.01), 0.);
        assert_eq!(flex(0.), 0.);
        assert!(flex(1.) > flex(0.4));
    }

    #[test]
    fn foliage_is_bounded_and_rooted_at_the_collision_proxy() {
        for (wood, leaves) in [
            deciduous(3, Vec3::ONE),
            evergreen(13, false),
            evergreen(32, true),
        ] {
            assert!(wood.batch.positions.iter().any(|p| p[1] < 0.));
            assert!(leaves.batch.positions.iter().any(|p| p[1] > 0.87));
            for surface in [wood, leaves] {
                assert_eq!(surface.uv.len(), surface.batch.positions.len());
                assert_eq!(surface.uv.len(), surface.bend.len());
                assert!(
                    surface
                        .bend
                        .iter()
                        .all(|w| w[0] >= 0. && w[0] < 0.08 && w[1] >= 0. && w[1] < 0.03)
                );
                assert!(surface.batch.indices.len() < 4500);
                for p in surface.batch.positions {
                    assert!((-0.12..1.2).contains(&p[1]));
                    assert!(Vec3::from_array(p).xz().length() < 0.53);
                }
                for n in surface.batch.normals {
                    assert!(Vec3::from_array(n).is_normalized());
                }
            }
        }
    }
}

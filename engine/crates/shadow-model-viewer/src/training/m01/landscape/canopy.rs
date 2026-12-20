//! Original metre-scaled woodland instances. Each form shares two meshes
//! across every nearby sector. Far trees stay in the inexpensive sector mesh.
use super::*;

#[derive(Default)]
pub(super) struct Surface {
    batch: Batch,
    uv: Vec<[f32; 2]>,
}

impl Surface {
    pub(super) fn finish(self) -> Mesh {
        self.batch
            .finish()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
    }

    pub(super) fn shrub(&mut self, at: Vec3, seed: u32) {
        for i in 0..26 {
            let id = seed * 47 + i;
            let dir = direction(i as f32 * 2.4);
            let start = at + dir * unit(id) * 0.23;
            let height = 0.36 + 0.75 * unit(id ^ 73);
            let end = start + dir * (0.88 - height * 0.53) + Vec3::Y * height;
            self.spray(
                start,
                end,
                dir.cross(Vec3::Y) * 0.42,
                Vec3::new(0.74, 0.81, 0.5) * (0.63 + unit(id ^ 33) * 0.64),
                Some(i % 4),
            );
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
            let u = (i + 1.) * 0.5;
            self.uv.extend(
                [[u, 1.], [u + 0.5, 1.], [u + 0.5, 0.], [u, 0.]]
                    .map(|p| (uv + Vec2::from_array(p) * span).to_array()),
            );
        }
    }
}

fn direction(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0., s)
}

fn deciduous(seed: u32, tint: Vec3) -> (Surface, Surface) {
    let (mut wood, mut leaves) = (Surface::default(), Surface::default());
    wood.limb(-Vec3::Y * 0.08, Vec3::Y * 0.89, 0.016, 0.003, 10);
    for i in 0..16 {
        let id = seed + i * 197;
        let t = i as f32 / 16.;
        let at = Vec3::Y * (0.24 + t * 0.53 + unit(id) * 0.04);
        let angle = i as f32 * 2.4 + unit(id ^ 25) * 0.52;
        let radius = (0.16 - 0.08 * t * t) * (0.83 + 0.34 * unit(id ^ 14));
        let knee = at + direction(angle) * radius * 0.5 + Vec3::Y * 0.079;
        let fork = knee
            + direction(angle + 0.32) * radius * 0.5
            + Vec3::Y * (0.047 + 0.05 * unit(id ^ 38));
        wood.limb(at, knee, 0.009 - 0.005 * t, 0.0045, 6);
        wood.limb(knee, fork, 0.0045, 0.0024, 5);
        for j in 0..3 {
            let az = angle + (j as f32 - 1.) * 1.17;
            let tip = fork
                + direction(az) * (0.065 - 0.026 * t)
                + Vec3::Y * (0.005 + 0.042 * unit(id + j));
            wood.limb(fork, tip, 0.0025, 0.0008, 4);
            for k in 0..3 {
                let key = id + 13 * j + k;
                let dir = direction(az + (k as f32 - 1.) * 1.34);
                let start = if k == 1 { fork } else { tip };
                let rise = 0.018 + 0.128 * unit(key ^ 88);
                let end = start + dir * (0.095 + unit(key ^ 57) * 0.05) + Vec3::Y * rise;
                let across = dir.cross(Vec3::Y) * (0.07 + 0.035 * unit(key ^ 6));
                let color = tint * (0.63 + 0.44 * t + 0.39 * unit(key ^ 40));
                leaves.spray(start, end, across, color, Some(hash(key) % 4));
            }
        }
    }
    (wood, leaves)
}

fn evergreen(seed: u32, pine: bool) -> (Surface, Surface) {
    let (mut wood, mut leaves) = (Surface::default(), Surface::default());
    wood.limb(-Vec3::Y * 0.09, Vec3::Y, 0.0145, 0.0015, 10);
    let bottom = if pine { 0.49 } else { 0.16 };
    let tint = if pine {
        Vec3::new(0.99, 1.12, 0.86)
    } else {
        Vec3::new(0.57, 0.78, 0.89)
    };
    for i in 0..15 {
        let t = i as f32 / 15.;
        let y = bottom + t * (0.98 - bottom);
        let radius = if pine {
            0.174 * (1. - 0.84 * t * t)
        } else {
            0.21 * (1. - 0.91 * t)
        };
        for j in 0..8 {
            let id = seed + i * 113 + j;
            let dir = direction(
                j as f32 * std::f32::consts::FRAC_PI_4 + i as f32 * 2.4 + unit(id) * 0.39,
            );
            let start = Vec3::Y * (y + 0.025 * unit(id ^ 6));
            let d = radius * (0.78 + 0.35 * unit(id ^ 39));
            let rise = if pine { 0.058 } else { -0.046 + 0.098 * t };
            let end = start + dir * d + Vec3::Y * (rise + unit(id ^ 48) * 0.038);
            let width = dir.cross(Vec3::Y) * d * 0.56;
            let color = tint * (0.61 + 0.52 * t + 0.27 * unit(id ^ 8));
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

impl Models {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &Finishes) -> Self {
        let mut forms = Vec::new();
        for i in 0..8 {
            let seed = i * 4123;
            let (wood, leaves, foliage) = if i < 4 {
                let tint = [
                    Vec3::new(1.43, 0.66, 0.3),
                    Vec3::new(0.81, 0.93, 0.63),
                    Vec3::new(1.59, 0.39, 0.13),
                    Vec3::new(1.36, 0.97, 0.35),
                ][i as usize];
                let (wood, leaves) = deciduous(seed, tint);
                (wood, leaves, materials.leaves.clone())
            } else {
                let (wood, leaves) = evergreen(seed, i >= 6);
                (wood, leaves, materials.needles.clone())
            };
            forms.push(Model {
                wood: meshes.add(wood.finish()),
                crown: meshes.add(leaves.finish()),
                foliage,
            });
        }
        Self {
            forms,
            bark: materials.bark.clone(),
        }
    }

    pub(super) fn spawn(&self, tree: &Tree, parent: Entity, commands: &mut Commands) {
        let index = match tree.form % 10 {
            0..=2 => tree.form % 4,
            3..=7 => 4 + (tree.form / 10) % 2,
            _ => 6 + (tree.form / 10) % 2,
        };
        let model = &self.forms[index as usize];
        let spread = tree.height * (0.82 + unit(tree.form ^ 52) * 0.34);
        let transform = Transform::from_translation(tree.foot)
            .with_rotation(Quat::from_rotation_y(
                unit(tree.form) * std::f32::consts::TAU,
            ))
            .with_scale(Vec3::new(spread, tree.height, spread));
        for (mesh, material) in [(&model.wood, &self.bark), (&model.crown, &model.foliage)] {
            commands.spawn((
                ChildOf(parent),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                transform,
                ExposedSurface::Draining,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

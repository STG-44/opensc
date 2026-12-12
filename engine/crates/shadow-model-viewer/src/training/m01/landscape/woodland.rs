use super::*;

#[derive(Component)]
pub(in crate::training::m01) struct Grove {
    index: usize,
    far: Handle<Mesh>,
    detailed: bool,
}

impl Landscape {
    pub(super) fn plant(&mut self, grid: &TerrainGrid, seed: u32) {
        let mut lanes = vec![Vec::new(); ACROSS * ACROSS];
        let mut exclude = |points: &[Vec2], margin: f32| {
            for pair in points.windows(2) {
                let a = pair[0];
                let b = pair[1];
                let lo = ((a.min(b) - Vec2::splat(margin)) / SECTOR).as_uvec2();
                let hi = ((a.max(b) + Vec2::splat(margin)) / SECTOR)
                    .as_uvec2()
                    .min(UVec2::splat(ACROSS as u32 - 1));
                for j in lo.y..=hi.y {
                    for i in lo.x..=hi.x {
                        lanes[j as usize * ACROSS + i as usize].push((a, b - a, margin * margin));
                    }
                }
            }
        };
        for road in &self.roads {
            exclude(&road.points, road.surface.width() / 2. + 2.4);
        }
        for yard in &self.yards {
            exclude(&yard.path, yard.half_width() + 1.6);
            if yard.enclosed() {
                exclude(
                    &[
                        yard.path[0],
                        yard.path[0] + (yard.path[0] - yard.path[1]).normalize() * 7.,
                    ],
                    7.5,
                );
            }
        }
        for bay in &self.parking {
            let extent = bay.heading * 4.;
            exclude(&[bay.centre - extent, bay.centre + extent], 4.);
        }
        for (index, segments) in lanes.iter().enumerate() {
            let origin = Vec2::new((index % ACROSS) as f32, (index / ACROSS) as f32) * SECTOR;
            for k in 0..400 {
                let id = hash(seed ^ (index as u32 * 400 + k));
                let p = origin
                    + Vec2::new(
                        (k % 20) as f32 + 0.12 + unit(id) * 0.76,
                        (k / 20) as f32 + 0.12 + unit(id ^ 11) * 0.76,
                    ) * 10.;
                let near = p.distance_squared(Vec2::new(1772., 2380.)) < 120. * 120.;
                let wave = (p.x * 0.021 + p.y * 0.012).sin() + (p.x * 0.008 - p.y * 0.029).sin();
                if unit(id ^ 12) > 0.51 + wave * 0.27 && !near {
                    continue;
                }
                if (p - Vec2::new(1778., 2382.))
                    .abs()
                    .cmplt(Vec2::new(24., 14.))
                    .all()
                    || segments.iter().any(|&(a, d, r)| {
                        let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
                        p.distance_squared(a + d * t) < r
                    })
                {
                    continue;
                }
                let foot = ground(grid, p);
                if foot.y < self.water + 0.85 || self.blocked(foot, foot) {
                    continue;
                }
                if self.buildings.iter().any(|b| {
                    (b.base - foot)
                        .xz()
                        .abs()
                        .cmplt(b.size.xz() * 0.5 + Vec2::splat(4.))
                        .all()
                }) {
                    continue;
                }
                let height = 7. + unit(id ^ 32) * 14.;
                self.add_bounds(p, Vec2::splat(height * 0.012));
                self.woods[index].push(Tree {
                    foot,
                    height,
                    form: hash(id ^ 7),
                });
            }
        }
    }
}

impl Batch {
    pub(super) fn crown(
        &mut self,
        base: Vec3,
        radius: f32,
        height: f32,
        color: Vec3,
        sides: usize,
        round: bool,
    ) {
        let point = |i: usize| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            Vec3::new(c, 0., -s) * radius
        };
        let top = base + Vec3::Y * height;
        for i in 0..sides {
            let a = point(i);
            let b = point((i + 1) % sides);
            let tint = color * (0.84 + 0.18 * (i % 3) as f32);
            if round {
                let low = base + Vec3::Y * height * 0.39;
                let high = base + Vec3::Y * height * 0.77;
                let rim = |j: usize| {
                    let j = (j % sides) as u32;
                    let jitter = unit(j ^ base.x.to_bits() ^ base.z.to_bits()) - 0.5;
                    point(j as usize) * (1. + jitter * 0.39) + Vec3::Y * jitter * height * 0.22
                };
                let (a, b) = (rim(i), rim(i + 1));
                self.face([base, low + b, low + a], tint * 0.64);
                self.face([low + a, low + b, high + b * 0.76, high + a * 0.76], tint);
                self.face([high + a * 0.76, high + b * 0.76, top], tint * 1.12);
            } else {
                self.face([base + a, base + b, top], tint);
            }
        }
    }
    fn forest(trees: &[Tree], near: bool) -> Mesh {
        let mut batch = Self::default();
        for t in trees {
            let h = t.height;
            let broadleaf = t.form % 10 < 3;
            let pine = t.form % 10 >= 8;
            let leaf = if broadleaf {
                [0x94602e, 0x626539, 0x9e4322, 0x847432][(t.form % 4) as usize]
            } else if pine {
                0x465739
            } else {
                0x244837
            };
            let tint = rgb(leaf) * (0.70 + unit(t.form) * 0.64);
            let p = t.foot;
            if !near {
                if broadleaf || pine {
                    let belt = p + Vec3::Y * h * if pine { 0.72 } else { 0.63 };
                    let radius = h * if pine { 0.19 } else { 0.265 };
                    let ring = [Vec3::X, -Vec3::Z, -Vec3::X, Vec3::Z].map(|d| belt + d * radius);
                    for i in 0..4 {
                        let (a, b) = (ring[i], ring[(i + 1) % 4]);
                        batch.face([a, b, p + Vec3::Y * h], tint);
                        batch.face([b, a, p + Vec3::Y * h * 0.28], tint * 0.76);
                    }
                    for axis in [Vec3::X, Vec3::Z] {
                        batch.face(
                            [p - axis * h * 0.022, p + axis * h * 0.022, belt],
                            rgb(0x4f3927),
                        );
                    }
                } else {
                    batch.crown(p - Vec3::Y * 0.8, h * 0.185, h + 0.8, tint, 6, false);
                }
                continue;
            }
            batch.solid(
                p + Vec3::Y * (h * 0.31 - 0.55),
                Vec3::new(h * 0.024, h * 0.62 + 1.2, h * 0.024),
                rgb(if t.form % 7 == 1 && broadleaf {
                    0xc9baa0
                } else {
                    0x574034
                }),
            );
            if broadleaf || pine {
                let spread = if pine { 0.118 } else { 0.161 };
                for i in 0..8 {
                    let (s, c) = (i as f32 * 2.4 + unit(t.form) * 6.).sin_cos();
                    let radius = (7 - i) as f32 * 0.015 + 0.056;
                    let y = if pine {
                        0.46 + i as f32 * 0.033
                    } else {
                        0.26 + i as f32 * 0.055
                    };
                    let centre = Vec3::new(s * radius, y + unit(t.form ^ i) * 0.06, c * radius);
                    batch.crown(
                        p + centre * h,
                        spread * h,
                        h * (0.28 + unit(t.form ^ i ^ 7) * 0.11),
                        tint * (0.7 + i as f32 * 0.063),
                        5,
                        true,
                    );
                }
            } else {
                for i in 0..8 {
                    let centre = p + Vec3::Y * h * (0.15 + 0.09 * i as f32);
                    let spread = h * (0.185 - i as f32 * 0.019);
                    let tip = centre + Vec3::Y * h * (0.34 - 0.017 * i as f32);
                    let branch = |j: u32| {
                        let j = j % 16;
                        let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_8 + i as f32).sin_cos();
                        let length = if j.is_multiple_of(2) {
                            0.82 + unit(t.form ^ j ^ i) * 0.31
                        } else {
                            0.68
                        };
                        centre + Vec3::new(c, 1. - length, -s) * spread * length
                    };
                    for j in 0..16 {
                        batch.face(
                            [branch(j), branch(j + 1), tip],
                            tint * (0.69 + 0.055 * i as f32 + 0.23 * unit(j + t.form % 100)),
                        );
                    }
                }
            }
            if t.form % 3 == 1 {
                for j in 0..3 {
                    let at =
                        p + Vec3::new(unit(t.form ^ j) - 0.5, -0.32, unit(t.form ^ j ^ 32) - 0.5)
                            * 1.7;
                    batch.crown(
                        at,
                        0.56 + unit(t.form ^ j),
                        1. + unit(t.form ^ j ^ 13),
                        rgb(0x53602b),
                        5,
                        true,
                    );
                }
            }
        }
        batch.finish()
    }
}

pub(super) fn spawn(
    world: &Landscape,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    matte: &Handle<StandardMaterial>,
) {
    for (index, trees) in world
        .woods
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_empty())
    {
        let far = meshes.add(Batch::forest(trees, false));
        commands.spawn((
            Name::new("Harz woodland"),
            Mesh3d(far.clone()),
            MeshMaterial3d(matte.clone()),
            ExposedSurface::Draining,
            Grove {
                index,
                far,
                detailed: false,
            },
        ));
    }
}

pub(in crate::training::m01) fn detail(
    site: Res<Blockout>,
    camera: Single<&Transform, With<crate::training::MapCamera>>,
    mut groves: Query<(&mut Mesh3d, &mut Grove)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(world) = &site.landscape else { return };
    for (mut mesh, mut grove) in &mut groves {
        let p = Vec3::new(
            (grove.index % ACROSS) as f32 + 0.5,
            0.,
            -((grove.index / ACROSS) as f32 + 0.5),
        ) * SECTOR;
        // Hysteresis prevents constant remeshing along a sector boundary.
        let distance =
            ((p - camera.translation).xz().abs() - Vec2::splat(SECTOR * 0.5)).max(Vec2::ZERO);
        let near = distance.length_squared()
            < if grove.detailed {
                250. * 250.
            } else {
                190. * 190.
            };
        if near != grove.detailed {
            mesh.0 = if near {
                meshes.add(Batch::forest(&world.woods[grove.index], true))
            } else {
                grove.far.clone()
            };
            grove.detailed = near;
        }
    }
}

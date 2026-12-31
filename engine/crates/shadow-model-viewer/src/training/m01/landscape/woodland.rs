use super::*;
use bevy::tasks::ComputeTaskPool;

#[derive(Component)]
pub(in crate::training::m01) struct Grove {
    index: usize,
    far: Handle<Mesh>,
    detailed: std::collections::BTreeMap<usize, [Entity; 2]>,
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
            if matches!(yard.kind(self), Kind::Shop | Kind::Bakery) {
                exclude(&yard.path, 7.9);
            }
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
        for station in forecourt::sites(self) {
            let p = forecourt::island(station);
            exclude(&[p - Vec2::Y * 16., p + Vec2::Y * 10.], 17.);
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
                    variety: canopy::variety(p, foot.y - self.water, id),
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
    // Two intersecting vertical planes per distant tree. Shift the top and
    // base slightly in opposite directions so the canopy also reads overhead.
    fn distant_forest<'a>(trees: impl Iterator<Item = &'a Tree>) -> Mesh {
        let capacity = trees.size_hint().1.unwrap_or_default();
        // Two indexed quads per tree. This also avoids repeated reallocations
        // when the camera replaces part of a grove with full tree models.
        let mut batch = Self {
            positions: Vec::with_capacity(capacity * 8),
            normals: Vec::with_capacity(capacity * 8),
            colors: Vec::with_capacity(capacity * 8),
            indices: Vec::with_capacity(capacity * 12),
        };
        let mut uv = Vec::with_capacity(capacity * 8);
        let mut bend = Vec::with_capacity(capacity * 8);
        for tree in trees {
            let h = tree.height;
            let (cell, tint) = match tree.variety {
                0..=2 => (0, Vec3::new(0.78, 0.74, 0.53)),
                3..=5 => (0, Vec3::new(0.37, 0.9, 0.59)),
                6..=8 => (1, Vec3::new(0.84, 0.79, 0.61)),
                9..=11 => (0, Vec3::new(1.03, 1.07, 0.75)),
                12..=19 => (2, Vec3::new(0.51, 0.87, 0.87)),
                _ => (3, Vec3::new(0.79, 0.92, 0.78)),
            };
            let u = 0.5 * (cell % 2) as f32 + 0.005;
            let v = 0.5 * (cell / 2) as f32 + 0.005;
            let color = tint * (0.73 + unit(tree.form) * 0.52);
            let (s, c) = (unit(tree.form ^ 72) * std::f32::consts::TAU).sin_cos();
            let spread = h * tree.spread() * 0.355;
            let base = tree.foot - Vec3::Y * h * 0.045;
            for dir in [Vec3::new(c, 0., s), Vec3::new(-s, 0., c)] {
                let edge = dir * spread;
                let top = tree.foot + (Vec3::Y + dir.cross(Vec3::Y) * 0.105) * h;
                batch.face([base - edge, base + edge, top + edge, top - edge], color);
                bend.extend([[0., 0.], [0., 0.], [h * 0.055, 0.], [h * 0.055, 0.]]);
                uv.extend([[u, v + 0.489], [u + 0.49, v + 0.489], [u + 0.49, v], [u, v]]);
            }
        }
        batch
            .finish()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, bend)
    }
}

// The trees are immutable after the survey has been graded. Workers can
// borrow the placements directly. Keep asset registration on the caller
// and in sector order, including gaps where the lake occupies a cell.
fn distant_sectors(woods: &[Vec<Tree>]) -> Vec<(usize, Mesh)> {
    ComputeTaskPool::get().scope(|scope| {
        for (index, trees) in woods
            .iter()
            .enumerate()
            .filter(|(_, trees)| !trees.is_empty())
        {
            scope.spawn(async move { (index, Batch::distant_forest(trees.iter())) });
        }
    })
}

pub(super) fn spawn(
    world: &Landscape,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    finishes: &Finishes,
) {
    commands.insert_resource(canopy::Models::new(meshes, finishes));
    for (index, mesh) in distant_sectors(&world.woods) {
        let far = meshes.add(mesh);
        commands.spawn((
            Name::new("Harz woodland"),
            bevy::light::NotShadowCaster,
            Mesh3d(far.clone()),
            MeshMaterial3d(finishes.woodland.clone()),
            crate::environment::vegetation::Plant,
            Grove {
                index,
                far,
                detailed: default(),
            },
        ));
    }
}

pub(in crate::training::m01) fn detail(
    site: Res<Blockout>,
    camera: Single<&Transform, With<crate::training::MapCamera>>,
    mut groves: Query<(Entity, &mut Grove)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<Vec3>>,
    models: Option<Res<canopy::Models>>,
    mut commands: Commands,
) {
    let Some(world) = &site.landscape else { return };
    let Some(models) = models else { return };
    let eye = camera.translation;
    if last.is_some_and(|p| eye.distance_squared(p) < 4.) {
        return;
    }
    *last = Some(eye);
    for (entity, mut grove) in &mut groves {
        let centre = Vec2::new(
            (grove.index % ACROSS) as f32 + 0.5,
            -((grove.index / ACROSS) as f32 + 0.5),
        ) * SECTOR;
        let gap = ((centre - eye.xz()).abs() - Vec2::splat(SECTOR * 0.5)).max(Vec2::ZERO);
        if grove.detailed.is_empty() && gap.length_squared() > ENTER * ENTER {
            continue;
        }
        let trees = &world.woods[grove.index];
        let mut changed = false;
        for (i, tree) in trees.iter().enumerate() {
            let d2 = (tree.foot + Vec3::Y * (0.5 * tree.height)).distance_squared(eye);
            if d2 > EXIT * EXIT {
                if let Some(parts) = grove.detailed.remove(&i) {
                    for part in parts {
                        commands.entity(part).despawn();
                    }
                    changed = true;
                }
            } else if d2 < ENTER * ENTER {
                grove.detailed.entry(i).or_insert_with(|| {
                    changed = true;
                    models.spawn(tree, entity, &mut commands)
                });
            }
        }
        if !changed {
            continue;
        }
        // Replace just this sector's distant silhouettes. Each tree appears
        // exactly once and retained trunks keep their handles and transforms.
        if grove.detailed.is_empty() {
            commands.entity(entity).insert(Mesh3d(grove.far.clone()));
        } else if grove.detailed.len() == trees.len() {
            commands.entity(entity).remove::<Mesh3d>();
        } else {
            let distant = trees
                .iter()
                .enumerate()
                .filter_map(|(i, t)| (!grove.detailed.contains_key(&i)).then_some(t));
            commands
                .entity(entity)
                .insert(Mesh3d(meshes.add(Batch::distant_forest(distant))));
        }
    }
}

// Camera-to-crown distance, in metres. Avoid switching every tree in a
// 200 m square as soon as the camera reaches one corner.
const ENTER: f32 = 82.;
const EXIT: f32 = 101.;

#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode};
    use super::*;

    #[test]
    fn parallel_groves_preserve_gaps_and_each_trees_geometry_and_wind_weights() {
        ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let tree = |i: usize| Tree {
            foot: Vec3::new(i as f32 * 8., 12., -27.),
            height: 8. + (i % 13) as f32,
            form: hash(i as u32),
            variety: i % 24,
        };
        let groves = [
            vec![],
            (0..400).map(tree).collect(),
            vec![],
            vec![tree(402)],
            (403..429).map(tree).collect(),
        ];
        let sectors = distant_sectors(&groves);
        assert_eq!(sectors.len(), 3);
        for ((actual, mesh), expected) in sectors.into_iter().zip([1, 3, 4]) {
            assert_eq!(actual, expected);
            let trees = &groves[expected];
            assert_eq!(mesh.count_vertices(), trees.len() * 8);
            assert_eq!(mesh.indices().unwrap().len(), trees.len() * 12);
            assert_eq!(mesh, Batch::distant_forest(trees.iter()));
        }
    }

    #[test]
    fn camera_crossing_the_forest_margin_reuses_the_far_mesh_and_drops_near_instances() {
        ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let index = world
            .woods
            .iter()
            .position(|trees| !trees.is_empty())
            .unwrap();
        let trees = &world.woods[index];
        let mut meshes = Assets::<Mesh>::default();
        let far = meshes.add(Batch::distant_forest(trees.iter()));
        let models = canopy::Models::new(&mut meshes, &Finishes::default());
        let count = trees.len();
        let edge = trees[0].foot + Vec3::Y * trees[0].height * 0.5;
        let mut app = App::new();
        app.insert_resource(site)
            .insert_resource(models)
            .insert_resource(meshes)
            .add_systems(Update, detail);
        let camera = app
            .world_mut()
            .spawn((
                crate::training::MapCamera,
                Transform::from_translation(edge),
            ))
            .id();
        let sector = app
            .world_mut()
            .spawn((
                Mesh3d(far.clone()),
                Grove {
                    index,
                    far: far.clone(),
                    detailed: default(),
                },
            ))
            .id();
        for (d, near) in [
            (400., false),
            (0., true),
            (90., true),
            (104., false),
            (90., false),
            (72., true),
            (400., false),
        ] {
            app.world_mut()
                .get_mut::<Transform>(camera)
                .unwrap()
                .translation = edge + Vec3::Y * d;
            app.update();
            let state = app.world().get::<Grove>(sector).unwrap();
            assert_eq!(state.detailed.contains_key(&0), near);
            let instances = app
                .world()
                .get::<Children>(sector)
                .map_or(0, |kids| kids.len());
            assert_eq!(instances, 2 * state.detailed.len());
            let mesh = app.world().get::<Mesh3d>(sector);
            if d == 400. {
                assert_eq!(instances, 0);
                assert_eq!(mesh.unwrap().0, far);
            }
            let proxies = mesh.map_or(0, |m| {
                app.world()
                    .resource::<Assets<Mesh>>()
                    .get(&m.0)
                    .unwrap()
                    .count_vertices()
                    / 8
            });
            assert_eq!(proxies + instances / 2, count);
        }
    }
}

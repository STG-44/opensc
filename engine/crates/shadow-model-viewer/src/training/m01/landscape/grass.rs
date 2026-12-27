//! M01 ground cover. Two overlapping densities follow the camera, not
//! the player. Only small world-space tiles inside the fade radii exist.
use super::*;
use crate::environment::{Quality, Weather, vegetation::Plant};
use std::collections::HashMap;

const TILE: f32 = 16.;
const COUNT: i32 = (SIZE / TILE) as i32;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Patch {
    cell: IVec2,
    fine: bool,
}

#[derive(Resource)]
pub(in crate::training::m01) struct Meadow {
    soil: Footing,
    blades: Handle<StandardMaterial>,
    live: HashMap<Patch, Option<Entity>>,
    last: Option<(Vec3, Quality)>,
    pending: bool,
}

// Four original cutouts. Each blade has a separate arch, taper and tint.
// Leave a gutter for the coarser mip levels and tint transparent texels.
fn tufts() -> Image {
    let mut texels = vec![[180u8, 190, 139, 0]; 512 * 128];
    for col in 0..4 {
        for n in 0..60 {
            let id = hash(col * 100 + n);
            let base = 20. + unit(id) * 88.;
            let lean = (base - 64.) * 0.31 + (unit(id ^ 77) - 0.5) * 55.;
            let h = (37. + unit(id ^ 8) * 80.) * (1. - (base - 64.).abs() * 0.005);
            let straw = n % 13 == 0;
            let color = if straw {
                Vec3::new(253., 205., 129.)
            } else {
                Vec3::new(202., 225., 174.)
            };
            let color = color * (0.64 + unit(id ^ 65) * 0.49);
            for y in 0..h as usize {
                let t = y as f32 / h;
                let x = base + lean * t * (0.4 + 0.6 * t);
                let radius = if straw && t > 0.79 {
                    1.25
                } else {
                    (1. - t * t) * (0.8 + unit(id ^ 81) * 1.38) + 0.24
                };
                let shade = color * (0.52 + t * 0.65);
                for j in x as i32 - 3..=x as i32 + 3 {
                    if !(4..124).contains(&j) {
                        continue;
                    }
                    let a = (radius + 0.5 - (j as f32 - x).abs()).clamp(0., 1.);
                    let pixel = &mut texels[y * 512 + col as usize * 128 + j as usize];
                    if a > 0. {
                        *pixel = [
                            shade.x as u8,
                            shade.y as u8,
                            shade.z as u8,
                            pixel[3].max((a * 255.) as u8),
                        ];
                    }
                }
            }
        }
    }
    finishes::pyramid(texels.into_iter().flatten().collect(), 512, 128, true)
}

pub(in crate::training::m01) fn prepare(
    mut commands: Commands,
    site: Res<Blockout>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Meadow {
        soil: Footing::new(&site),
        blades: materials.add(StandardMaterial {
            base_color_texture: Some(images.add(tufts())),
            alpha_mode: AlphaMode::Mask(0.39),
            cull_mode: None,
            perceptual_roughness: 0.94,
            ..default()
        }),
        live: default(),
        last: None,
        pending: false,
    });
}

impl Patch {
    fn radius(self, q: Quality) -> f32 {
        let far = match q {
            Quality::Low => 40.,
            Quality::High => 80.,
            _ => 62.,
        };
        if self.fine { far * 0.53 } else { far }
    }

    fn distance(self, p: Vec2) -> f32 {
        let centre = (self.cell.as_vec2() + 0.5) * TILE;
        ((centre - p).abs() - Vec2::splat(TILE * 0.5))
            .max(Vec2::ZERO)
            .length()
    }

    fn inside(self, p: Vec2, quality: Quality, extra: f32) -> bool {
        self.cell.min_element() >= 0
            && self.cell.max_element() < COUNT
            && self.distance(p) < self.radius(quality) + extra
    }

    // Conservative height bound over every survey cell touched by this
    // patch. At high zoom the shader has already lowered the blades.
    fn within_fade(self, grid: &TerrainGrid, eye: Vec3, q: Quality, margin: f32) -> bool {
        let radius = self.radius(q) + margin;
        let horizontal = self.distance(Vec2::new(eye.x, -eye.z));
        if horizontal >= radius {
            return false;
        }
        let cell = (self.cell.as_vec2() * TILE / (grid.config.edge * WORLD_SCALE))
            .round()
            .as_uvec2();
        let mut highest = f32::NEG_INFINITY;
        for y in cell.y..=cell.y + 4 {
            for x in cell.x..=cell.x + 4 {
                highest = highest.max(grid.sample(x as usize, y as usize) * WORLD_SCALE);
            }
        }
        let vertical = (eye.y - highest - 1.).max(0.);
        horizontal * horizontal + vertical * vertical <= radius * radius
    }

    fn build(
        self,
        grid: &TerrainGrid,
        site: &Blockout,
        soil: &Footing,
        quality: Quality,
    ) -> Option<Mesh> {
        let world = site.landscape.as_ref()?;
        let origin = self.cell.as_vec2() * TILE;
        let seed = hash((self.cell.x + self.cell.y * COUNT) as u32 * 2 + self.fine as u32);
        let side = match (self.fine, quality) {
            (true, Quality::Low) => 32,
            (false, Quality::Low) => 18,
            (true, _) => 46,
            (false, _) => 24,
        };
        let mut mesh = Batch::default();
        let mut uv = Vec::new();
        let mut weights = Vec::new();
        for i in 0..side * side {
            let id = hash(i ^ seed);
            let p = origin
                + (Vec2::new((i % side) as f32, (i / side) as f32)
                    + Vec2::new(unit(id), unit(id ^ 7)))
                    * (TILE / side as f32);
            let foot = ground(grid, p);
            if foot.y < world.water + shore::BAND
                || world.blocked(foot, foot)
                || soil.at(site, foot, 0., 0.) != Ground::Grass
                || roads::trampled(p)
                || ((1758.5..1761.5).contains(&p.x) && (2387.5..2402.).contains(&p.y))
                || site.objects.iter().any(|o| {
                    (o.centre - foot)
                        .xz()
                        .abs()
                        .cmplt(o.size.xz() * 0.5 + Vec2::splat(0.12))
                        .all()
                })
            {
                continue;
            }
            let patch = 0.5
                + 0.23 * (p.x * 0.72 + p.y * 0.37).sin()
                + 0.20 * (p.y * 1.21 - p.x * 0.34).cos();
            let dry = (0.14 + patch * 0.51 + (unit(id ^ 55) - 0.5) * 0.62).clamp(0., 1.);
            let tint = rgb(0x819447).lerp(rgb(0xc5ab62), dry) * (0.84 + 0.48 * unit(id ^ 11));
            let width = if self.fine { 0.19 } else { 0.31 } * (0.77 + unit(id ^ 9) * 0.52);
            let axis = Vec2::from_angle(unit(id ^ 178) * std::f32::consts::TAU) * width;
            let end =
                |q: Vec2| ground(grid, q.clamp(Vec2::ZERO, Vec2::splat(SIZE))) - Vec3::Y * 0.023;
            let a = end(p - axis);
            let b = end(p + axis);
            let h = (0.19 + 0.23 * patch)
                * (0.64 + unit(id ^ 21) * 0.68)
                * if self.fine { 0.84 } else { 1.17 };
            let lean = axis.perp() * (unit(id ^ 239) - 0.5) * 0.87;
            let rise = Vec3::new(lean.x, h, -lean.y);
            let start = mesh.positions.len();
            mesh.face([a, b, b + rise, a + rise], tint);
            // Bias normals up for diffuse light on fine blades seen edge-on.
            let up = Vec3::new(-axis.x, 0., axis.y) * (b.y - a.y) / (4. * width * width);
            mesh.normals[start..].fill((Vec3::Y + up).normalize().to_array());
            let u = (id % 4) as f32 * 0.25;
            uv.extend([[u, 0.01], [u + 0.25, 0.01], [u + 0.25, 0.99], [u, 0.99]]);
            let fade = -self.radius(quality) * (0.82 + 0.18 * unit(id ^ 46));
            weights.extend([[0., fade], [0., fade], [h, fade], [h, fade]]);
        }
        if uv.is_empty() {
            return None;
        }
        Some(
            mesh.finish()
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, weights),
        )
    }
}

fn visible(p: Vec2, q: Quality) -> impl Iterator<Item = Patch> {
    let cell = (p / TILE).floor().as_ivec2();
    (-6..=6)
        .flat_map(move |y| {
            (-6..=6).flat_map(move |x| {
                [true, false].map(|fine| Patch {
                    cell: cell + IVec2::new(x, y),
                    fine,
                })
            })
        })
        .filter(move |tile| tile.inside(p, q, 4.))
}

pub(in crate::training::m01) fn stream(
    mut commands: Commands,
    camera: Single<&Transform, With<crate::training::MapCamera>>,
    site: Res<Blockout>,
    preview: Res<Preview>,
    weather: Res<Weather>,
    mut meadow: ResMut<Meadow>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(grid) = preview.grid.as_ref() else {
        return;
    };
    let p = Vec2::new(camera.translation.x, -camera.translation.z);
    let q = weather.quality;
    if !meadow.pending
        && meadow.last.is_some_and(|(old, quality)| {
            quality == q && old.distance_squared(camera.translation) < 9.
        })
    {
        return;
    }
    let reset = meadow.last.is_some_and(|(_, quality)| quality != q);
    meadow.last = Some((camera.translation, q));
    meadow.live.retain(|tile, entity| {
        if !reset && tile.within_fade(grid, camera.translation, q, 10.) {
            return true;
        }
        if let Some(e) = entity {
            commands.entity(*e).despawn();
        }
        false
    });
    // Make a long pan bounded work. Recompute the frontier if the player
    // moves again, so stale requests cannot fill the queue.
    let mut missing: Vec<_> = visible(p, q)
        .filter(|tile| {
            !meadow.live.contains_key(tile) && tile.within_fade(grid, camera.translation, q, 4.)
        })
        .collect();
    const BUDGET: usize = 8;
    meadow.pending = missing.len() > BUDGET;
    if meadow.pending {
        missing.sort_by_cached_key(|tile| tile.distance(p).to_bits());
        missing.truncate(BUDGET);
    }
    let soil = &meadow.soil;
    let fresh = bevy::tasks::ComputeTaskPool::get().scope(|pool| {
        for tile in missing {
            let site = &*site;
            pool.spawn(async move { (tile, tile.build(grid, site, soil, q)) });
        }
    });
    for (tile, mesh) in fresh {
        let entity = mesh.map(|m| {
            commands
                .spawn((
                    Name::new("Meadow grass"),
                    Mesh3d(meshes.add(m)),
                    MeshMaterial3d(meadow.blades.clone()),
                    Plant,
                    bevy::light::NotShadowCaster,
                ))
                .id()
        });
        meadow.live.insert(tile, entity);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    #[test]
    fn high_camera_retires_patches_after_the_blades_fade() {
        let (grid, _) = decode(WORLD_TERRAIN).unwrap();
        let eye = ground(&grid, Vec2::new(1760., 2384.));
        let patch = Patch {
            cell: IVec2::new(110, 149),
            fine: false,
        };
        assert!(patch.within_fade(&grid, eye, Quality::High, 4.));
        assert!(!patch.within_fade(&grid, eye + Vec3::Y * 170., Quality::High, 10.));
    }

    #[test]
    fn streamed_cover_is_repeatable_rooted_and_bounded_across_m01() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let soil = Footing::new(&site);
        for (x, y) in [
            (1782., 2380.),
            (2138., 2214.),
            (840., 1584.),
            (3000., 800.),
            (3330., 3460.),
            (520., 3000.),
        ] {
            let p = Vec2::new(x, y);
            assert!(visible(p, Quality::High).count() < 160);
            assert!(visible(p, Quality::Low).count() < visible(p, Quality::High).count());
            let patch = Patch {
                cell: (p / TILE).as_ivec2(),
                fine: true,
            };
            let make = || patch.build(&grid, &site, &soil, Quality::Medium).unwrap();
            let mesh = make();
            let attr = Mesh::ATTRIBUTE_POSITION;
            let roots = mesh.attribute(attr).unwrap();
            assert_eq!(
                roots.get_bytes(),
                make().attribute(attr).unwrap().get_bytes()
            );
            let bevy::mesh::VertexAttributeValues::Float32x3(positions) = roots else {
                panic!()
            };
            for group in positions.as_chunks::<4>().0 {
                let a = Vec3::from_array(group[0]);
                let b = Vec3::from_array(group[1]);
                let centre = (a + b) * 0.5;
                assert_eq!(soil.at(&site, centre, 0., 0.), Ground::Grass);
                for end in [a, b] {
                    assert!((player::surface(&grid, end).unwrap() - end.y - 0.023).abs() < 0.001);
                }
            }
        }
        for corner in [Vec2::ZERO, Vec2::splat(SIZE)] {
            assert!(
                visible(corner, Quality::High)
                    .all(|patch| patch.cell.min_element() >= 0 && patch.cell.max_element() < COUNT)
            );
        }
    }
}

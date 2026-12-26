//! Two local cylindrical reflection maps shared by the M01 facades and
//! vehicles. Store only the land and canopy. The sky changes with weather.
use super::*;
use bevy::{
    asset::uuid_handle,
    pbr::{ExtendedMaterial, MaterialExtension},
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::f32::consts::{PI, TAU};

const SHADER: Handle<Shader> = uuid_handle!("3ae627b9-9317-48a1-9f92-1123ee3a5f67");
const WIDTH: usize = 1024;
const HEIGHT: usize = 256;
const HQ: Vec2 = Vec2::new(1784., 2381.);
const VILLAGE: Vec2 = Vec2::new(2140., 2215.);

#[derive(Asset, TypePath, Debug, Clone, AsBindGroup, Default)]
struct Pane {
    #[uniform(100)]
    sun_day: Vec4,
    #[uniform(101)]
    weather: Vec4,
    #[uniform(102)]
    surface: Vec4,
    #[texture(103)]
    #[sampler(104)]
    hills: Handle<Image>,
}
impl MaterialExtension for Pane {
    fn fragment_shader() -> ShaderRef {
        SHADER.clone().into()
    }
}

type Glass = ExtendedMaterial<StandardMaterial, Pane>;

pub(in crate::training::m01) fn install(app: &mut App) {
    app.world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(
            SHADER.id(),
            Shader::from_wesl(
                crate::environment::shader_source("glass.wesl", include_str!("glass.wesl")),
                "opensc/environment/glass.wesl",
            ),
        )
        .expect("window shader ID");
    app.add_plugins(MaterialPlugin::<Glass>::default())
        .add_systems(PostStartup, prepare)
        .add_systems(PostUpdate, update);
}

fn elevation(dy: f32, distance: f32) -> usize {
    ((0.5 + dy.atan2(distance) / PI) * HEIGHT as f32)
        .round()
        .clamp(0., HEIGHT as f32) as usize
}

fn panorama(grid: &TerrainGrid, world: &Landscape, centre: Vec2) -> Vec<u8> {
    let eye = ground(grid, centre) + Vec3::Y * 1.8;
    let mut pixels = vec![[0u8; 4]; WIDTH * HEIGHT];
    for x in 0..WIDTH {
        let bearing = Vec2::from_angle((x as f32 + 0.5) * TAU / WIDTH as f32 - PI);
        let mut last = 0;
        for i in 1..=54 {
            let dist = i as f32 * 4.;
            let p = centre + bearing * Vec2::new(1., -1.) * dist;
            let h = ground(grid, p).y;
            let top = elevation(h.max(world.water) - eye.y, dist);
            let color = if h < world.water {
                [53, 85, 94, 255]
            } else if i < 5 {
                [107, 101, 70, 255]
            } else {
                [80, 93, 61, 255]
            };
            for y in last..top {
                pixels[y * WIDTH + x] = color;
            }
            last = last.max(top);
        }
    }
    let mut trees = world
        .woods
        .iter()
        .flatten()
        .filter_map(|tree| {
            let delta = tree.foot - eye;
            let distance = delta.xz().length();
            (4. ..200.)
                .contains(&distance)
                .then_some((distance, delta, tree))
        })
        .collect::<Vec<_>>();
    trees.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    for (distance, d, tree) in trees {
        let h = tree.height;
        let top = elevation(d.y + h, distance);
        let bottom = elevation(d.y + 0.28 * h, distance);
        let centre_x = ((0.5 + d.z.atan2(d.x) / TAU) * WIDTH as f32) as i32;
        let radius =
            ((h * tree.spread() * 0.28).atan2(distance) * WIDTH as f32 / TAU).ceil() as i32;
        let tint = match tree.variety {
            0..=2 => [129, 77, 38, 255],
            3..=5 => [91, 99, 55, 255],
            6..=11 => [143, 91, 43, 255],
            _ => [41, 63, 50, 255],
        };
        for y in bottom..top {
            let v = (y - bottom) as f32 / (top - bottom) as f32;
            let shape = if tree.variety >= 12 {
                1. - v
            } else {
                (1. - (2. * v - 1.).powi(2)).sqrt()
            };
            let r =
                (radius as f32 * shape * (0.71 + unit(y as u32 ^ tree.form) * 0.32)).round() as i32;
            for dx in -r..=r {
                let x = (centre_x + dx).rem_euclid(WIDTH as i32) as usize;
                let index = y * WIDTH + x;
                if unit(index as u32 ^ tree.form) > 0.075 {
                    pixels[index] = tint;
                }
            }
        }
    }
    pixels.into_iter().flatten().collect()
}

fn prepare(
    mut commands: Commands,
    site: Res<Blockout>,
    preview: Res<Preview>,
    panes: Query<(Entity, &Glazing, &MeshMaterial3d<StandardMaterial>)>,
    base: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<Glass>>,
    mut images: ResMut<Assets<Image>>,
) {
    let grid = preview.grid.as_ref().expect("M01 survey");
    let world = site.landscape.as_ref().expect("M01 landscape");
    let pool = bevy::tasks::ComputeTaskPool::get();
    let maps = pool.scope(|scope| {
        for centre in [HQ, VILLAGE] {
            scope.spawn(async move { panorama(grid, world, centre) });
        }
    });
    let hills = images.add(finishes::pyramid(
        maps.into_iter().flatten().collect(),
        WIDTH,
        HEIGHT * 2,
        true,
    ));
    let mut shared = std::collections::HashMap::new();
    for (entity, kind, handle) in &panes {
        if matches!(kind, Glazing::Lamp) {
            continue;
        }
        let glass = shared.entry(handle.id()).or_insert_with(|| {
            materials.add(Glass {
                base: base.get(handle).expect("M01 window base").clone(),
                extension: Pane {
                    hills: hills.clone(),
                    ..default()
                },
            })
        });
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(glass.clone()));
    }
}

fn update(
    weather: Res<crate::environment::Weather>,
    squad: Res<super::super::Squad>,
    windows: Query<(&Glazing, &MeshMaterial3d<Glass>)>,
    mut materials: ResMut<Assets<Glass>>,
) {
    let sample = weather.sample();
    let (sun_day, conditions) = sample.reflected_sky();
    let (wet, snow) = sample.ground_conditions();
    let office = scenery::office_powered(&squad);
    let phase = (weather.elapsed / 32.).rem_euclid(1.) as f32;
    for (kind, handle) in &windows {
        let glow = kind.emission(1. - sample.daylight(), office);
        let surface = Vec4::new(
            wet,
            snow,
            if conditions.w > 0. { phase } else { 0. },
            f32::from(matches!(kind, Glazing::Vehicle)),
        );
        let Some(m) = materials.get(handle) else {
            continue;
        };
        let e = &m.extension;
        if e.sun_day == sun_day
            && e.weather == conditions
            && e.surface == surface
            && m.base.emissive == glow
        {
            continue;
        }
        if let Some(mut pane) = materials.get_mut(handle) {
            pane.base.emissive = glow;
            pane.extension.sun_day = sun_day;
            pane.extension.weather = conditions;
            pane.extension.surface = surface;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    #[test]
    fn reflection_maps_preserve_sky_and_distinguish_the_two_horizons() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let hq = panorama(&grid, world, HQ);
        let village = panorama(&grid, world, VILLAGE);
        assert_ne!(hq, village);
        for pixels in [hq, village] {
            let data = pixels.as_chunks::<4>().0;
            assert_eq!(data.len(), WIDTH * HEIGHT);
            assert!(data[..WIDTH].iter().all(|p| p[3] == 255));
            assert!(data[WIDTH * (HEIGHT - 1)..].iter().all(|p| p[3] == 0));
            assert!(data[WIDTH * HEIGHT / 2..].iter().any(|p| p[3] == 255));
        }
    }
}

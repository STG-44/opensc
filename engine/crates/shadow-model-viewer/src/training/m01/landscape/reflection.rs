//! A local planar raster pass for the landing. One unlit silhouette mesh,
//! isolated from the world, its shadows, the lake itself and the HUD.
use super::*;
use crate::{
    environment::{Quality, Weather},
    training::MapCamera,
};
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    light::NotShadowCaster,
    render::render_resource::TextureFormat,
};

const LANDING: Vec2 = Vec2::new(1760., -2396.);
const LAYER: usize = 7;

#[derive(Component)]
pub(super) struct Mirror(f32);

fn scenery(site: &Blockout, grid: &TerrainGrid, world: &Landscape) -> Batch {
    let level = world.water;
    let (mut model, _) = landing::build(grid, level);
    let lamp = landing::lamp_post(grid, level);
    model.solid(
        lamp + Vec3::Y * 2.13,
        Vec3::new(0.27, 0.42, 0.27),
        rgb(0xb79555),
    );
    // Keep the undersides of the piles and hull above the reflected eye.
    // Otherwise they would project onto unrelated water behind the pier.
    for p in &mut model.positions {
        p[1] = p[1].max(level);
    }
    let near = |p: Vec3| p.xz().distance_squared(LANDING) < 230. * 230.;
    for b in world.buildings.iter().filter(|b| near(b.base)) {
        scenery::silhouette(&mut model, b);
    }
    model.solid(
        site.centre + Vec3::Y * site.wall_height * 0.5,
        Vec3::new(site.size.x, site.wall_height, site.size.y),
        rgb(0xb39973),
    );
    for tree in world.woods.iter().flatten().filter(|t| near(t.foot)) {
        let h = tree.height;
        let conifer = tree.variety >= 12;
        let tint = match tree.variety {
            0..=2 => 0x835128,
            3..=5 => 0x67703c,
            6..=11 => 0x955f28,
            _ => 0x294238,
        };
        let bottom = tree.foot + Vec3::Y * h * 0.31;
        model.crown(
            bottom,
            h * tree.spread() * 0.27,
            h * 0.69,
            rgb(tint),
            5,
            !conifer,
        );
        model.solid(
            tree.foot + Vec3::Y * h * 0.23,
            Vec3::new(0.22, h * 0.46, 0.22),
            rgb(0x423926),
        );
    }
    let step = grid.config.edge * WORLD_SCALE;
    let centre = LANDING * Vec2::new(1., -1.);
    let lo = ((centre - Vec2::splat(232.)) / step).as_uvec2();
    let hi = ((centre + Vec2::splat(232.)) / step).as_uvec2();
    for y in lo.y..hi.y {
        for x in lo.x..hi.x {
            let at = |x: u32, y: u32| {
                Vec3::new(
                    x as f32 * step,
                    grid.sample(x as usize, y as usize) * WORLD_SCALE,
                    -(y as f32) * step,
                )
            };
            let [a, b, c, d] = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
            for face in [[a, b, c], [a, c, d]] {
                if face.iter().any(|p| p.y > level) {
                    let tint =
                        rgb(0x80704c).lerp(rgb(0x495b36), ((a.y - level) / 9.).clamp(0., 1.));
                    model.face(face.map(|p| p.with_y(p.y.max(level))), tint);
                }
            }
        }
    }
    model
}

// The environment resolves Auto against the adapter before this runs.
// A Low-only session never allocates a second render target.
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare(
    mut commands: Commands,
    site: Res<Blockout>,
    preview: Res<Preview>,
    weather: Res<Weather>,
    water: Single<&MeshMaterial3d<water::Water>>,
    mut lakes: ResMut<Assets<water::Water>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut ready: Local<bool>,
) {
    if *ready || weather.quality == Quality::Low {
        return;
    }
    let world = site.landscape.as_ref().expect("M01 landscape");
    let grid = preview.grid.as_ref().expect("M01 terrain");
    let mut image = Image::new_target_texture(512, 256, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = bevy::image::ImageSampler::linear();
    let target = images.add(image);
    lakes
        .get_mut(&water.0)
        .expect("M01 lake")
        .extension
        .reflection = Some(target.clone());
    commands.spawn((
        Name::new("Reflected bank and landing"),
        Mesh3d(meshes.add(scenery(&site, grid, world).finish())),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        RenderLayers::layer(LAYER),
        NotShadowCaster,
    ));
    commands.spawn((
        Name::new("Landing reflection"),
        Mirror(world.water),
        Camera3d::default(),
        // Overscan beyond the main camera so wave distortion near the
        // edge can still sample the bank. Match the scale in lake.wesl.
        Projection::Perspective(PerspectiveProjection {
            fov: std::f32::consts::FRAC_PI_3,
            ..default()
        }),
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            is_active: false,
            ..default()
        },
        RenderTarget::from(target),
        RenderLayers::layer(LAYER),
        Msaa::Off,
        Tonemapping::None,
        bevy::render::view::DebandDither::Disabled,
    ));
    *ready = true;
}

fn reflected(source: &Transform, level: f32) -> Transform {
    let mut pos = source.translation;
    pos.y = 2. * level - pos.y;
    let forward = *source.forward();
    Transform::from_translation(pos).looking_to(forward.with_y(-forward.y), Vec3::Y)
}

fn strength(source: &Transform, level: f32, quality: Quality) -> f32 {
    if quality == Quality::Low || source.translation.y < level + 0.05 {
        return 0.;
    }
    let distance = source.translation.xz().distance(LANDING);
    1. - crate::environment::smooth(70., 125., distance)
}

pub(super) fn follow(
    weather: Res<Weather>,
    main: Single<&Transform, With<MapCamera>>,
    mut mirror: Single<(&Mirror, &mut Transform, &mut Camera), Without<MapCamera>>,
    mut amount: ResMut<VisibilityFactor>,
) {
    let (plane, transform, camera) = &mut *mirror;
    let value = strength(&main, plane.0, weather.quality);
    amount.0 = value;
    camera.is_active = value > 0.;
    if camera.is_active {
        **transform = reflected(&main, plane.0);
    }
}

#[derive(Resource, Default)]
pub(super) struct VisibilityFactor(pub(super) f32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflected_view_maps_the_water_plane_to_vertically_flipped_screen_space() {
        let level = 4.35;
        let target = Vec3::new(LANDING.x, level, LANDING.y);
        for offset in [
            Vec3::new(17., 6., -3.),
            Vec3::new(-7., 34., 9.),
            Vec3::new(0., 3., 14.),
        ] {
            let camera = Transform::from_translation(target + offset).looking_at(target, Vec3::Y);
            let image = reflected(&camera, level);
            for p in [target, target + Vec3::X * 3., target - Vec3::Z * 4.] {
                let view = |pose: &Transform| pose.rotation.inverse() * (p - pose.translation);
                let a = view(&camera);
                let b = view(&image);
                assert!(a.with_y(-a.y).distance(b) < 0.001);
            }
            assert_eq!(strength(&camera, level, Quality::Low), 0.);
            assert_eq!(strength(&camera, level, Quality::High), 1.);
        }
        let remote = Transform::from_translation(target + Vec3::new(128., 6., 0.));
        assert_eq!(strength(&remote, level, Quality::Medium), 0.);
    }
}

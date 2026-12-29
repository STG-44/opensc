//! Keep HUD text and hit testing in window coordinates on high-DPI screens.
//! The world renders once at logical size and a single sprite presents it.
use super::*;
use crate::vehicle::weather::MissionSun;
use bevy::camera::{RenderTarget, ShadowLodOrigin, visibility::RenderLayers};
use bevy::light::{CascadeShadowConfig, ShadowFilteringMethod};

const OUTPUT_LAYER: usize = 10;

#[derive(Component)]
struct Canvas;

#[derive(Resource)]
struct Presentation {
    scene: Entity,
    display: Entity,
    canvas: Entity,
    size: Vec2,
}

fn use_canvas(quality: crate::environment::Quality, scale: f32) -> bool {
    use crate::environment::Quality;
    matches!(quality, Quality::Auto | Quality::Low) && scale > 1.2
}

fn texture(size: Vec2) -> Image {
    let extent = size.round().max(Vec2::ONE).as_uvec2();
    let mut image =
        Image::new_target_texture(extent.x, extent.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

// Re-evaluate the output path when the window moves between monitors.
// The world camera survives the switch, including its orbit and input state.
fn sync_output(
    mut commands: Commands,
    options: Res<crate::environment::Options>,
    camera: Single<(Entity, &mut Projection), With<MapCamera>>,
    window: Single<&Window>,
    mut images: ResMut<Assets<Image>>,
    presentation: Option<Res<Presentation>>,
    mut roots: Query<&mut UiTargetCamera>,
) {
    let size = window.size();
    if size.min_element() < 1.
        || use_canvas(options.quality, window.scale_factor()) == presentation.is_some()
    {
        return;
    }
    let (scene, mut projection) = camera.into_inner();
    // A new render target can have the same dimensions as the previous
    // one. Ask the camera system to refresh its scale and projection too.
    projection.set_changed();
    if let Some(p) = presentation {
        for mut root in &mut roots {
            if root.0 == p.display {
                root.0 = scene;
            }
        }
        commands
            .entity(scene)
            .insert(RenderTarget::default())
            .remove::<ShadowLodOrigin>();
        commands.entity(p.canvas).despawn();
        commands.entity(p.display).despawn();
        commands.remove_resource::<Presentation>();
        return;
    }
    let target = images.add(texture(size));
    commands
        .entity(scene)
        .insert((RenderTarget::from(target.clone()), ShadowLodOrigin));
    let display = commands
        .spawn((
            Name::new("M01 native HUD"),
            Camera2d,
            Camera {
                order: 1,
                ..default()
            },
            IsDefaultUiCamera,
            Msaa::Off,
            RenderLayers::layer(OUTPUT_LAYER),
        ))
        .id();
    let canvas = commands
        .spawn((
            Name::new("M01 scene output"),
            Sprite {
                custom_size: Some(size),
                ..Sprite::from_image(target)
            },
            Canvas,
            RenderLayers::layer(OUTPUT_LAYER),
        ))
        .id();
    commands.insert_resource(Presentation {
        scene,
        display,
        canvas,
        size,
    });
}

fn route_hud(p: Res<Presentation>, mut roots: Query<&mut UiTargetCamera>) {
    for mut target in &mut roots {
        if (p.is_added() || target.is_changed()) && target.0 == p.scene {
            target.0 = p.display;
        }
    }
}

fn resize(
    window: Single<&Window>,
    mut p: ResMut<Presentation>,
    mut sprite: Single<&mut Sprite, With<Canvas>>,
    mut camera: Single<&mut RenderTarget, With<MapCamera>>,
    mut images: ResMut<Assets<Image>>,
) {
    let size = window.size();
    if size == p.size || size.min_element() < 1. {
        return;
    }
    // Swap both references together. The render graph can finish its
    // previous frame before Bevy releases the old texture.
    let target = images.add(texture(size));
    sprite.image = target.clone();
    sprite.custom_size = Some(size);
    **camera = RenderTarget::from(target);
    p.size = size;
}

// Keep the same sun and 100 m shadow reach at every setting. The Low
// profile renders the scene into one cascade and uses hardware filtering.
// Use the resolved weather profile, including changes during a mission.
pub(super) fn shadow_quality(
    mut commands: Commands,
    weather: Res<crate::environment::Weather>,
    camera: Single<(Entity, Option<&ShadowFilteringMethod>), With<MapCamera>>,
    mut cascades: Single<&mut CascadeShadowConfig, With<MissionSun>>,
) {
    let low = weather.quality == crate::environment::Quality::Low;
    let (count, filter) = if low {
        (1, ShadowFilteringMethod::Hardware2x2)
    } else {
        (2, ShadowFilteringMethod::Gaussian)
    };
    if cascades.bounds.len() != count {
        **cascades = sun_cascades(count);
    }
    let (entity, current) = *camera;
    if current.copied().unwrap_or_default() != filter {
        commands.entity(entity).insert(filter);
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        (
            sync_output,
            (resize, route_hud).run_if(resource_exists::<Presentation>),
        )
            .chain(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::Quality;
    #[test]
    fn low_keeps_sun_reach_and_restores_both_cascades_on_quality_change() {
        use crate::environment::{Options, Weather};
        let mut app = App::new();
        let sky = Daylight {
            rotation: Quat::IDENTITY,
            color: Color::WHITE,
            source: serde_json::json!({}),
            tables: None,
        };
        app.insert_resource(Weather::new(&sky, &Options::default(), None))
            .add_systems(Update, shadow_quality);
        let camera = app.world_mut().spawn(MapCamera).id();
        let sun = app.world_mut().spawn((MissionSun, sun_cascades(2))).id();
        let other = app.world_mut().spawn(sun_cascades(2)).id();
        for quality in [
            Quality::Medium,
            Quality::Low,
            Quality::High,
            Quality::Low,
            Quality::Medium,
        ] {
            app.world_mut().resource_mut::<Weather>().quality = quality;
            app.update();
            let world = app.world();
            let actual = world.get::<CascadeShadowConfig>(sun).unwrap();
            let filter = world
                .get::<ShadowFilteringMethod>(camera)
                .copied()
                .unwrap_or_default();
            if quality == Quality::Low {
                assert_eq!(actual.bounds, [100.]);
                assert_eq!(filter, ShadowFilteringMethod::Hardware2x2);
            } else {
                assert_eq!(actual.bounds, [20., 100.]);
                assert_eq!(filter, ShadowFilteringMethod::Gaussian);
            }
            assert_eq!(
                world.get::<CascadeShadowConfig>(other).unwrap().bounds,
                [20., 100.]
            );
        }
    }

    #[test]
    fn retina_resize_keeps_one_camera_for_the_world_and_one_native_hud() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .init_resource::<crate::environment::Options>();
        install(&mut app);
        let mut window = Window::default();
        window.resolution.set_scale_factor(2.);
        window.resolution.set_physical_resolution(2560, 1440);
        let screen = app.world_mut().spawn(window).id();
        let scene = app
            .world_mut()
            .spawn((MapCamera, Projection::default()))
            .id();
        let ui = app.world_mut().spawn(UiTargetCamera(scene)).id();
        app.update();
        let display = app.world().resource::<Presentation>().display;
        assert_eq!(
            app.world().get::<UiTargetCamera>(ui).unwrap().entity(),
            display
        );
        assert!(app.world().get::<IsDefaultUiCamera>(display).is_some());
        let target = |app: &App| {
            app.world()
                .get::<RenderTarget>(scene)
                .unwrap()
                .as_image()
                .unwrap()
                .clone()
        };
        let original = target(&app);
        let size = |app: &App, handle: &Handle<Image>| {
            app.world()
                .resource::<Assets<Image>>()
                .get(handle)
                .unwrap()
                .size()
        };
        assert_eq!(size(&app, &original), UVec2::new(1280, 720));
        app.world_mut()
            .get_mut::<Window>(screen)
            .unwrap()
            .resolution
            .set_physical_resolution(2000, 1400);
        let menu = app.world_mut().spawn(UiTargetCamera(scene)).id();
        app.update();
        let resized = target(&app);
        assert_ne!(original, resized);
        assert_eq!(size(&app, &resized), UVec2::new(1000, 700));
        assert_eq!(
            app.world().get::<UiTargetCamera>(menu).unwrap().entity(),
            display
        );
        app.update();
        assert_eq!(target(&app), resized);
    }

    #[test]
    fn moving_between_monitors_routes_existing_hud_and_releases_old_output() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .init_resource::<crate::environment::Options>();
        install(&mut app);
        let window = app.world_mut().spawn(Window::default()).id();
        let scene = app
            .world_mut()
            .spawn((MapCamera, Projection::default(), RenderTarget::default()))
            .id();
        let hud = app.world_mut().spawn(UiTargetCamera(scene)).id();
        let other = app.world_mut().spawn_empty().id();
        let unrelated = app.world_mut().spawn(UiTargetCamera(other)).id();
        let set_scale = |app: &mut App, scale: f32| {
            let mut w = app.world_mut().get_mut::<Window>(window).unwrap();
            w.resolution.set_scale_factor(scale);
            w.resolution
                .set_physical_resolution((1280. * scale) as u32, (720. * scale) as u32);
        };
        set_scale(&mut app, 1.);
        app.update();
        assert!(!app.world().contains_resource::<Presentation>());
        for scale in [2., 1.25, 1.5] {
            set_scale(&mut app, scale);
            app.update();
            let p = app.world().resource::<Presentation>();
            let (display, canvas) = (p.display, p.canvas);
            assert_eq!(p.size, Vec2::new(1280., 720.));
            assert_eq!(
                app.world().get::<UiTargetCamera>(hud).unwrap().entity(),
                display
            );
            assert!(app.world().get::<ShadowLodOrigin>(scene).is_some());
            app.update();
            assert_eq!(app.world().resource::<Presentation>().display, display);
            set_scale(&mut app, 1.);
            app.update();
            let world = app.world();
            assert!(!world.contains_resource::<Presentation>());
            assert!(world.get_entity(display).is_err() && world.get_entity(canvas).is_err());
            assert!(matches!(
                world.get::<RenderTarget>(scene),
                Some(RenderTarget::Window(_))
            ));
            assert!(world.get::<ShadowLodOrigin>(scene).is_none());
            assert_eq!(world.get::<UiTargetCamera>(hud).unwrap().entity(), scene);
            assert_eq!(
                world.get::<UiTargetCamera>(unrelated).unwrap().entity(),
                other
            );
        }
    }

    #[test]
    fn logical_target_preserves_native_and_explicit_quality_modes() {
        assert!(use_canvas(Quality::Auto, 2.));
        assert!(use_canvas(Quality::Low, 1.5));
        assert!(!use_canvas(Quality::Auto, 1.));
        assert!(!use_canvas(Quality::Medium, 2.));
        assert!(!use_canvas(Quality::High, 2.));
        assert_eq!(
            texture(Vec2::new(1280., 720.)).size(),
            UVec2::new(1280, 720)
        );
        assert_eq!(texture(Vec2::ZERO).size(), UVec2::ONE);
    }
}

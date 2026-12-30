//! Budget only the filtering of the campaign camera's sky lighting.
//! Keep the full-size diffuse and specular textures bound between updates.
use super::MapCamera;
use crate::environment::{Options, Quality, Weather};
use bevy::{
    light::EnvironmentMapLight,
    pbr::{
        ExtractedAtmosphere, LightProbeComponent, RenderViewLightProbes,
        generate::{RenderEnvironmentMap, extract_generated_environment_map_entities},
    },
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems, sync_world::RenderEntity,
    },
};
use std::time::Duration;

const TRANSITION: Duration = Duration::from_millis(250);
const STEADY: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
struct Sky {
    at: Duration,
    texture: AssetId<Image>,
    sun: Vec4,
    cloud: Vec4,
    altitude: f32,
    flash: f32,
    revision: u64,
}

#[derive(Default)]
struct History {
    last: Option<Sky>,
    warmup: u8,
}

impl History {
    fn needs_filter(&mut self, sky: Sky) -> bool {
        let previous = self.last;
        if previous.is_none_or(|old| old.texture != sky.texture) {
            // Allow for asynchronous pipeline creation and texture uploads.
            self.warmup = 16;
        } else if previous.is_some_and(|old| {
            old.revision != sky.revision
                || old.sun.distance_squared(sky.sun) > 0.0001
                || old.cloud.distance_squared(sky.cloud) > 0.0004
                || (old.flash - sky.flash).abs() > 0.02
        }) {
            // Filtering can read the previous frame's atmospheric capture.
            self.warmup = self.warmup.max(2);
        } else if self.warmup == 0
            && previous.is_some_and(|old| {
                // Compare against the last filtered capture, so many tiny
                // changes cannot accumulate without eventually refreshing.
                // The probe samples the atmosphere at camera altitude, but
                // is independent of camera yaw and horizontal panning.
                let changing = old.sun.distance_squared(sky.sun) >= 0.002_f32.powi(2)
                    || old.cloud.distance_squared(sky.cloud) >= 0.005_f32.powi(2)
                    || (old.flash - sky.flash).abs() >= 0.005
                    || (old.altitude - sky.altitude).abs() >= 16.;
                let period = if changing { TRANSITION } else { STEADY };
                sky.at.saturating_sub(old.at) < period
            })
        {
            return false;
        }
        self.warmup = self.warmup.saturating_sub(1);
        self.last = Some(sky);
        true
    }
}

type SkyView<'a> = (RenderEntity, &'a EnvironmentMapLight, &'a GlobalTransform);

fn reuse_skylight(
    mut commands: Commands,
    views: Extract<Query<SkyView<'_>, With<MapCamera>>>,
    options: Extract<Res<Options>>,
    weather: Extract<Res<Weather>>,
    time: Extract<Res<Time<Real>>>,
    mut history: Local<History>,
) {
    let Ok((view, light, pose)) = views.single() else {
        *history = History::default();
        return;
    };
    if options.quality != Quality::Auto || weather.quality != Quality::Medium {
        *history = History::default();
        return;
    }
    let (sun, cloud) = weather.sample().reflected_sky();
    let sky = Sky {
        at: time.elapsed(),
        texture: light.specular_map.id(),
        sun,
        cloud,
        altitude: pose.translation().y,
        flash: weather.flash,
        revision: weather.restore_revision(),
    };
    if !history.needs_filter(sky) {
        // Bevy 0.20 extracts this work request every frame. Removing just
        // the request skips downsampling and convolution. The environment
        // light and both of its output images stay on the camera.
        commands.entity(view).remove::<RenderEnvironmentMap>();
    }
}

type SkyProbes = RenderViewLightProbes<EnvironmentMapLight>;

// The campaign always pairs its atmosphere with a generated environment
// map. Bevy gathers probes before the first GPU image upload, so its first
// extraction can have an atmosphere but no probe bindings. Use the final
// mesh pipeline from the outset. An empty probe list binds Bevy's fallback
// textures and sets view_cubemap_index to -1, contributing no sky light.
// The next extraction replaces it when the actual maps become available.
fn prepare_sky_bindings(
    mut commands: Commands,
    waiting: Query<Entity, (With<ExtractedAtmosphere>, Without<SkyProbes>)>,
) {
    for view in &waiting {
        commands
            .entity(view)
            .insert(EnvironmentMapLight::create_render_view_light_probes(
                None,
                &default(),
            ));
    }
}

pub(super) fn install(app: &mut App) {
    if let Some(renderer) = app.get_sub_app_mut(RenderApp) {
        renderer
            .add_systems(
                ExtractSchedule,
                reuse_skylight.after(extract_generated_environment_map_entities),
            )
            .add_systems(
                Render,
                prepare_sky_bindings
                    .after(RenderSystems::ExtractCommands)
                    .before(RenderSystems::PrepareAssets),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_waiting_sky_views_receive_empty_bindings() {
        use bevy::pbr::environment_map::EnvironmentMapIds;
        let mut app = App::new();
        app.add_systems(Update, prepare_sky_bindings);
        let sky = || ExtractedAtmosphere {
            inner_radius: 1.,
            outer_radius: 2.,
            ground_albedo: Vec3::ZERO,
            medium: default(),
            world_to_atmosphere: Mat4::IDENTITY,
        };
        let camera = app.world_mut().spawn(sky()).id();
        let other = app.world_mut().spawn_empty().id();
        app.update();
        assert!(
            app.world()
                .get::<SkyProbes>(camera)
                .unwrap()
                .binding_index_to_textures
                .is_empty()
        );
        assert!(app.world().get::<SkyProbes>(other).is_none());
        let mut uploaded = EnvironmentMapLight::create_render_view_light_probes(None, &default());
        uploaded.binding_index_to_textures.push(EnvironmentMapIds {
            diffuse: default(),
            specular: default(),
        });
        app.world_mut().entity_mut(camera).insert(uploaded);
        app.update();
        assert_eq!(
            app.world()
                .get::<SkyProbes>(camera)
                .unwrap()
                .binding_index_to_textures
                .len(),
            1
        );
        app.world_mut()
            .entity_mut(camera)
            .remove::<(ExtractedAtmosphere, SkyProbes)>();
        app.update();
        assert!(app.world().get::<SkyProbes>(camera).is_none());
    }

    fn warmed() -> (History, Sky) {
        let mut history = History::default();
        let sky = Sky {
            at: Duration::ZERO,
            texture: Handle::<Image>::default().id(),
            sun: Vec4::X,
            cloud: Vec4::ZERO,
            altitude: 15.,
            flash: 0.,
            revision: 1,
        };
        for _ in 0..16 {
            assert!(history.needs_filter(sky));
        }
        assert!(!history.needs_filter(sky));
        (history, sky)
    }

    #[test]
    fn stable_sky_refreshes_on_real_time_even_with_a_paused_mission() {
        let (mut history, mut sky) = warmed();
        for ms in 1..2000 {
            sky.at = Duration::from_millis(ms);
            assert!(!history.needs_filter(sky));
        }
        sky.at = STEADY;
        assert!(history.needs_filter(sky));
        assert!(!history.needs_filter(sky));
        sky.at += STEADY;
        assert!(history.needs_filter(sky));
    }

    #[test]
    fn ordinary_sun_motion_reuses_the_map_but_twilight_and_zoom_refresh_sooner() {
        let (mut history, mut sky) = warmed();
        for ms in (250..2000).step_by(250) {
            sky.at = Duration::from_millis(ms);
            // The default two-hour day advances by 0.05 degrees per second.
            sky.sun.y = (ms as f32 * 0.00005).to_radians().sin();
            assert!(!history.needs_filter(sky));
        }
        sky.at = STEADY;
        assert!(history.needs_filter(sky));
        for change in 0..4 {
            let (mut history, mut sky) = warmed();
            match change {
                0 => sky.sun.w += 0.003,
                1 => sky.cloud.y += 0.006,
                2 => sky.altitude += 17.,
                _ => sky.flash += 0.006,
            }
            sky.at = TRANSITION - Duration::from_millis(1);
            assert!(!history.needs_filter(sky));
            sky.at = TRANSITION;
            assert!(history.needs_filter(sky));
            sky.at += TRANSITION;
            assert!(!history.needs_filter(sky));
        }
    }

    #[test]
    fn sky_changes_and_restores_refresh_twice_before_reuse() {
        let (mut history, mut sky) = warmed();
        for change in 0..4 {
            match change {
                0 => sky.sun = Vec4::Y,
                1 => sky.cloud = Vec4::X,
                2 => sky.flash = 0.5,
                _ => sky.revision += 1,
            }
            assert!(history.needs_filter(sky));
            assert!(history.needs_filter(sky));
            assert!(!history.needs_filter(sky));
        }
        // Gradual changes accumulate relative to the last filtered sky.
        sky.sun.x = 0.007;
        assert!(!history.needs_filter(sky));
        sky.sun.x += 0.007;
        assert!(history.needs_filter(sky));
    }

    #[test]
    fn a_replaced_map_gets_a_new_warmup() {
        let (mut history, mut sky) = warmed();
        let mut assets = Assets::<Image>::default();
        let replacement = assets.add(Image::default());
        sky.texture = replacement.id();
        for _ in 0..16 {
            assert!(history.needs_filter(sky));
        }
        assert!(!history.needs_filter(sky));
    }
}

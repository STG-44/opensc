//! Shared sky/weather presentation. Original installation data is read-only.
use crate::{daylight, inventory::Inventory, player, training, tutorial::Tutorial};
use bevy::prelude::*;
mod audio;
mod checkpoint;
mod debug;
mod diagnostics;
mod particles;
pub(crate) mod profile;
mod shared;
mod sky;
mod surfaces;
pub(crate) mod vegetation;
pub(crate) use audio::{Gain, WeatherShelter};
pub(crate) use checkpoint::WeatherCheckpoint;
pub(crate) use diagnostics::Probe;
pub(crate) use profile::{MissionClimate, Options, Preset, Quality, Sample};
pub(crate) use surfaces::ExposedSurface;
pub(crate) fn prepare_shelter(
    commands: &mut Commands,
    scene: &crate::map_scene::MapScene,
    roofs: impl IntoIterator<Item = [Vec3; 3]>,
) {
    let mut shelter = particles::Shelter::prepare(scene);
    for triangle in roofs {
        shelter.add(triangle, None);
    }
    commands.insert_resource(shelter);
}
pub(crate) fn shader_source(name: &str, embedded: &'static str) -> std::borrow::Cow<'static, str> {
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("OPENSC_WEATHER_SHADER_DIR") {
        let path = std::path::PathBuf::from(root).join(name);
        if let Ok(text) = std::fs::read_to_string(path) {
            return std::borrow::Cow::Owned(text);
        }
    }
    let _ = name;
    std::borrow::Cow::Borrowed(embedded)
}

/// Scene-specific artistic fill at night. This affects presentation only.
#[derive(Component)]
pub(crate) struct NightFill {
    pub ambient: f32,
    pub moon: f32,
}

/// Campaign listeners set the local acoustic response before weather playback.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WeatherPlayback;

pub(crate) struct EnvironmentPlugin;
impl Plugin for EnvironmentPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Options>()
            .init_resource::<audio::Gain>()
            .add_plugins((
                sky::SkyPlugin,
                particles::ParticlePlugin,
                surfaces::SurfacePlugin,
            ))
            .add_systems(
                Update,
                (
                    sky::initialize,
                    debug::input,
                    control,
                    crate::hud::clock,
                    sky::update,
                    particles::update,
                    surfaces::update.run_if(not(resource_exists::<shared::Active>)),
                    audio::update.in_set(WeatherPlayback),
                    diagnostics::probe,
                    debug::panel,
                )
                    .chain()
                    .after(training::CameraUpdate)
                    .before(crate::vehicle::weather::animate),
            );
    }
}

#[derive(Resource)]
pub(crate) struct MenuPaused;

/// Current scene-wide conditions consumed by HUD, effects, and vehicles.
pub(crate) struct EnvironmentSample {
    profile: Sample,
    hour: f32,
    sun_to: Vec3,
    sun_color: Vec3,
    daylight: f32,
    illumination: f32,
    wetness: f32,
    snow_cover: f32,
}

impl EnvironmentSample {
    pub(crate) fn wind(&self) -> Vec2 {
        self.profile.wind
    }

    // Twilight still lights the sky, but sunlight from below the terrain
    // must not light distant geometry beyond the last shadow cascade.
    fn direct_sun(&self) -> f32 {
        self.profile.sun * smooth(0., 0.14, self.sun_to.y)
    }

    pub(crate) fn reflected_sky(&self) -> (Vec4, Vec4) {
        (
            self.sun_to.extend(self.daylight),
            Vec4::new(
                self.profile.cloud,
                self.direct_sun(),
                self.profile.dust,
                self.profile.rain,
            ),
        )
    }

    pub(crate) fn daylight(&self) -> f32 {
        self.daylight
    }

    pub(crate) fn ground_conditions(&self) -> (f32, f32) {
        (self.wetness, self.snow_cover)
    }

    pub(crate) fn precipitation(&self) -> (f32, f32, f32) {
        (self.profile.rain, self.profile.snow, self.profile.thunder)
    }

    pub(crate) fn minute_of_day(&self) -> u16 {
        // Adding whole hours can place an exact minute a few float ULPs below
        // its boundary. Round to centiseconds before dropping the seconds.
        let centiseconds = (f64::from(self.hour) * 360_000.).round() as u32;
        (centiseconds / 6_000 % 1440) as u16
    }

    pub(crate) fn clock_label(&self) -> String {
        let minutes = self.minute_of_day();
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

#[derive(Resource)]
pub(crate) struct Weather {
    environment: EnvironmentSample,
    from: Sample,
    transition: f32,
    selected: Preset,
    mission_climate: Option<MissionClimate>,
    mission_hours: f64,
    pub quality: Quality,
    pub elapsed: f64,
    restore_revision: u64,
    clock_hours: f64,
    clock_options: (Option<f32>, f32),
    initial_hour: f32,
    pub flash: f32,
    pub strike: Option<Vec3>,
    pub strike_generation: u64,
    pub thunder_generation: u64,
    pub thunder_distance: f32,
    lightning_time: f32,
    lightning_age: f32,
    thunder_delay: Option<f32>,
    rng: u32,
    tables: Option<daylight::Tables>,
    pub fixed_time: Option<f32>,
    pub paused: bool,
    legacy_preview: Option<String>,
}
impl Weather {
    /// Campaign time follows the mission clock, independent of lighting overrides.
    pub(crate) fn mission_minutes(&self) -> u64 {
        (self.mission_hours * 60.).floor() as u64
    }

    pub fn new(
        daylight: &daylight::Daylight,
        options: &Options,
        mission_climate: Option<MissionClimate>,
    ) -> Self {
        let preview = daylight.source["environment_preview"]
            .as_str()
            .map(str::to_string);
        let initial_hour = mission_climate.map_or_else(
            || {
                daylight.source["sample_hour"]
                    .as_f64()
                    .or_else(|| daylight.source["initial_hour"].as_f64())
                    .unwrap_or(12.) as f32
            },
            |climate| climate.start_hour,
        );
        let sample = Sample::default();
        let start_wetness = mission_climate.map_or(0., |climate| climate.start_wetness);
        let mut result = Self {
            environment: EnvironmentSample {
                profile: sample,
                hour: initial_hour,
                sun_to: Vec3::Y,
                sun_color: Vec3::ONE,
                daylight: 1.,
                illumination: 1.,
                wetness: start_wetness,
                snow_cover: 0.,
            },
            from: sample,
            transition: 1.,
            selected: options.preset,
            mission_climate,
            mission_hours: 0.,
            quality: options.quality,
            elapsed: 0.,
            restore_revision: 0,
            clock_hours: 0.,
            clock_options: (options.hour, options.day_minutes),
            initial_hour,
            flash: 0.,
            strike: None,
            strike_generation: 0,
            thunder_generation: 0,
            thunder_distance: 0.,
            lightning_time: 8.,
            lightning_age: 10.,
            thunder_delay: None,
            rng: 0x5343_2026,
            tables: daylight.tables.clone(),
            fixed_time: None,
            paused: false,
            legacy_preview: preview,
        };
        let sample = result.preset_sample(options.preset);
        result.environment.profile = sample;
        result.from = sample;
        result.light(options, 0.);
        result
    }
    pub(crate) fn restore_revision(&self) -> u64 {
        self.restore_revision
    }

    pub(crate) fn sample(&self) -> &EnvironmentSample {
        &self.environment
    }

    pub fn prepare_snapshot(&mut self, probe: &Probe, options: &Options, focus: Vec3) {
        if let Some(seconds) = probe.time {
            let mut left = seconds;
            while left > 0. {
                let step = left.min(0.1);
                self.advance(step, options, focus);
                left -= step;
            }
            self.fixed_time = Some(seconds);
            if probe.force_flash {
                self.strike = Some(focus + Vec3::new(-65., 0., 45.));
                self.strike_generation += 1;
                self.lightning_age = 0.001;
                self.flash = flash_envelope(self.lightning_age) * self.environment.profile.thunder;
            }
        }
    }
    fn light(&mut self, options: &Options, dt: f32) {
        if self.clock_options != (options.hour, options.day_minutes) {
            self.clock_options = (options.hour, options.day_minutes);
            self.clock_hours = 0.;
        }
        self.clock_hours += elapsed_game_hours(options, dt);
        let legacy_hour = self
            .legacy_preview
            .as_deref()
            .map(|p| if p.starts_with("night-") { 0. } else { 12. });
        let start = options.hour.or(legacy_hour).unwrap_or(self.initial_hour);
        let hours = if self.mission_climate.is_some() && options.hour.is_none() {
            self.mission_hours
        } else {
            self.clock_hours
        };
        let environment = &mut self.environment;
        // Wrap before narrowing the accumulated clock. Rounding 29:51 as
        // a single f32 could leave the HUD just below the 05:51 boundary.
        let hour = (f64::from(start) + hours).rem_euclid(24.) as f32;
        environment.hour = if hour >= 24. { 0. } else { hour };
        // Source lighting tables may direct light downward even at midnight.
        // The same solar path drives both the mission clock and manual previews.
        let angle = (environment.hour - 6.) * std::f32::consts::PI / 12.;
        let (sin, cos) = angle.sin_cos();
        environment.sun_to = Vec3::new(-cos, sin * 0.9, sin * 0.4).normalize();
        environment.sun_color = self
            .tables
            .as_ref()
            .filter(|_| options.hour.is_none() && self.legacy_preview.is_none())
            .and_then(|tables| tables.sample(environment.hour).ok())
            .map_or(Vec3::ONE, |(_, color)| color);
        environment.daylight = smooth(-0.08, 0.18, environment.sun_to.y);
        environment.illumination = environment.daylight * (0.48 + 0.52 * environment.profile.sun);
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }
    fn preset_sample(&self, preset: Preset) -> Sample {
        match (preset, self.mission_climate) {
            (Preset::Mission, Some(climate)) => climate.sample(self.mission_hours as f32),
            (Preset::Mission, None)
                if self
                    .legacy_preview
                    .as_deref()
                    .is_some_and(|s| s.ends_with("-rain")) =>
            {
                Preset::Rain.sample()
            }
            _ => preset.sample(),
        }
    }
    fn set_debug_preset(&mut self, preset: Preset) {
        self.selected = preset;
        self.environment.profile = self.preset_sample(preset);
        self.from = self.environment.profile;
        self.transition = 1.;
    }
    fn current_profile(&self) -> Sample {
        let target = self.preset_sample(self.selected);
        if self.transition == 1. {
            target
        } else {
            self.from.blend(target, smooth(0., 1., self.transition))
        }
    }

    pub(crate) fn advance(&mut self, dt: f32, options: &Options, focus: Vec3) {
        self.mission_hours += elapsed_game_hours(options, dt);
        if self.selected != options.preset {
            self.from = self.environment.profile;
            self.transition = 0.;
            self.selected = options.preset;
        }
        self.transition = (self.transition + dt / 12.).min(1.);
        let profile = self.current_profile();
        self.environment.profile = profile;
        self.elapsed += f64::from(dt);
        self.environment.wetness = (self.environment.wetness
            + dt * (profile.rain * 0.05 + profile.hail * 0.01 - profile.sun * 0.0015))
            .clamp(0., 1.);
        self.environment.snow_cover = (self.environment.snow_cover
            + dt * (profile.snow * 0.004
                - ((profile.temperature - 1.).max(0.) * 0.0004 + profile.rain * 0.002)))
            .clamp(0., 1.);
        self.light(options, dt);
        self.lightning_age += dt;
        self.flash = flash_envelope(self.lightning_age) * profile.thunder;
        if let Some(delay) = &mut self.thunder_delay {
            *delay -= dt;
            if *delay <= 0. {
                self.thunder_generation += 1;
                self.thunder_delay = None;
            }
        }
        if profile.thunder > 0.05 {
            self.lightning_time -= dt * profile.thunder;
            if self.lightning_time <= 0. {
                let angle = self.random() * std::f32::consts::TAU;
                let distance = 65. + self.random() * 180.;
                self.strike =
                    Some(focus + Vec3::new(angle.cos() * distance, 0., angle.sin() * distance));
                self.thunder_distance = distance;
                self.thunder_delay = Some(distance / 343.);
                self.strike_generation += 1;
                self.lightning_age = 0.;
                self.flash = profile.thunder;
                self.lightning_time = 9. + self.random() * 20.;
            }
        }
    }
}

fn elapsed_game_hours(options: &Options, dt: f32) -> f64 {
    if options.day_minutes > 0. {
        f64::from(dt) * 24. / (f64::from(options.day_minutes) * 60.)
    } else {
        0.
    }
}

pub(crate) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn flash_envelope(age: f32) -> f32 {
    if age < 0.08 {
        1. - age / 0.08
    } else if (0.15..0.24).contains(&age) {
        (1. - (age - 0.15) / 0.09) * 0.65
    } else {
        0.
    }
}
#[allow(clippy::too_many_arguments)]
fn control(
    time: Res<Time>,
    options: Res<Options>,
    weather: Option<ResMut<Weather>>,
    mut conditions: Option<ResMut<crate::vehicle::weather::Conditions>>,
    p: Option<Res<player::Player>>,
    squad: Option<Res<training::Squad>>,
    inv: Option<Res<Inventory>>,
    tutorial: Option<Res<Tutorial>>,
    menu_paused: Option<Res<MenuPaused>>,
    orbit: Option<Res<training::Orbit>>,
) {
    let Some(mut w) = weather else {
        return;
    };
    let paused = p.is_some_and(|p| p.playback.paused)
        || squad.is_some_and(|group| group.frozen())
        || inv.is_some_and(|i| i.open)
        || tutorial.is_some_and(|t| t.pausing())
        || menu_paused.is_some();
    w.paused = paused;
    let focus = orbit.map_or(Vec3::ZERO, |o| o.target);
    if paused {
        w.light(&options, 0.);
    } else {
        let dt = if w.fixed_time.is_some() {
            0.
        } else {
            time.delta_secs().clamp(0., 0.25)
        };
        w.advance(dt, &options, focus);
    }
    if let Some(c) = conditions.as_mut() {
        let sample = w.sample();
        c.illumination = sample.illumination;
        c.rain = sample.profile.rain;
    }
}

pub(crate) fn cleanup(commands: &mut Commands) {
    commands.queue(debug::cleanup);
    commands.remove_resource::<Weather>();
    commands.remove_resource::<MenuPaused>();
    commands.remove_resource::<sky::Visuals>();
    commands.remove_resource::<particles::Particles>();
    commands.remove_resource::<particles::Shelter>();
    commands.remove_resource::<surfaces::Surfaces>();
    commands.remove_resource::<audio::WeatherAudio>();
    commands.remove_resource::<WeatherShelter>();
    commands.remove_resource::<diagnostics::Probe>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_clock_and_sun_wrap_through_midnight_together() {
        let daylight = daylight::Daylight {
            rotation: Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::NEG_Y),
            color: Color::WHITE,
            source: serde_json::json!({"initial_hour": 12. + 4. / 60.}),
            tables: None,
        };
        let options = Options::default();
        let mut weather = Weather::new(&daylight, &options, None);
        assert_eq!(weather.sample().clock_label(), "12:04");
        assert_eq!(weather.sample().daylight, 1.);
        weather.advance(4. * 300., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "16:04");
        weather.advance((8. * 60. - 4.) * 5., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "00:00");
        assert_eq!(weather.sample().daylight, 0.);
        assert!(weather.sample().sun_to.y < 0.);
        weather.advance(351. * 5., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "05:51");
        assert!(weather.sample().daylight > 0.);
        assert_eq!(weather.sample().direct_sun(), 0.);
        assert_eq!(weather.sample().reflected_sky().1.y, 0.);
        weather.advance(9. * 5., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "06:00");
        assert!(weather.sample().sun_to.y.abs() < 0.0001);
        assert!(weather.sample().daylight > 0. && weather.sample().daylight < 1.);
    }

    #[test]
    fn arrival_weather_follows_game_time_and_survives_preview_overrides() {
        let layout: serde_json::Value =
            serde_json::from_str(include_str!("../../../../assets/m01/blockout.json")).unwrap();
        let climate = serde_json::from_value::<MissionClimate>(layout["climate"].clone())
            .unwrap()
            .validate()
            .unwrap();
        let daylight = daylight::Daylight {
            rotation: Quat::IDENTITY,
            color: Color::WHITE,
            source: serde_json::json!({}),
            tables: None,
        };
        let mut options = Options::default();
        let mut weather = Weather::new(&daylight, &options, Some(climate));
        assert_eq!(weather.sample().clock_label(), "05:36");
        assert_eq!(weather.sample().illumination, 0.);
        assert_eq!(weather.sample().profile.rain, 0.18);
        assert_eq!(weather.sample().profile.visibility, 95.);
        assert_eq!(weather.sample().wetness, 0.5);

        weather.advance(195., &options, Vec3::ZERO);
        let middle_rain = weather.sample().profile.rain;
        let middle_visibility = weather.sample().profile.visibility;
        assert_eq!(weather.sample().clock_label(), "06:15");
        assert!((0. ..0.18).contains(&middle_rain));
        assert!((95. ..1800.).contains(&middle_visibility));
        assert!(weather.sample().illumination > 0.);

        options.day_minutes = 0.;
        options.hour = Some(23.);
        options.preset = Preset::Clear;
        weather.advance(0., &options, Vec3::ZERO);
        assert_eq!(weather.sample().profile.rain, middle_rain);
        weather.advance(12., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "23:00");
        assert_eq!(weather.sample().profile.rain, 0.);
        options.hour = None;
        options.preset = Preset::Mission;
        weather.advance(0., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "06:15");
        assert_eq!(weather.sample().profile.rain, 0.);
        weather.advance(12., &options, Vec3::ZERO);
        assert_eq!(weather.sample().profile.rain, middle_rain);
        assert_eq!(weather.sample().profile.visibility, middle_visibility);

        options.day_minutes = 120.;
        weather.advance(150., &options, Vec3::ZERO);
        assert_eq!(weather.sample().clock_label(), "06:45");
        assert_eq!(weather.sample().profile.rain, 0.);
        assert_eq!(weather.sample().profile.visibility, 1800.);
    }

    #[test]
    fn lightning_is_bounded_and_does_not_flash_continuously() {
        assert_eq!(flash_envelope(0.), 1.);
        assert_eq!(flash_envelope(0.1), 0.);
        for i in 0..1000 {
            assert!((0.0..=1.).contains(&flash_envelope(i as f32 / 1000.)));
        }
        assert_eq!(flash_envelope(10.), 0.);
    }
}

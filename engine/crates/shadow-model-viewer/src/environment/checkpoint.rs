use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeatherCheckpoint {
    preset: Preset,
    selected: Preset,
    hour_override: Option<f32>,
    day_minutes: f32,
    elapsed: f64,
    mission_hours: f64,
    clock_hours: f64,
    from: Sample,
    transition: f32,
    wetness: f32,
    snow_cover: f32,
    lightning_time: f32,
    rng: u32,
}

impl WeatherCheckpoint {
    pub(crate) fn mission_minutes(&self) -> u64 {
        (self.mission_hours * 60.).floor() as u64
    }

    pub fn is_valid(self) -> bool {
        Options::valid_clock(self.hour_override, self.day_minutes)
            && [self.elapsed, self.mission_hours, self.clock_hours]
                .into_iter()
                .all(|value| value.is_finite() && value >= 0.)
            && self.mission_hours <= self.elapsed
            && self.clock_hours <= self.elapsed
            && [self.wetness, self.snow_cover, self.transition]
                .into_iter()
                .all(|value| (0. ..=1.).contains(&value))
            && self.from.is_valid()
            && (0. ..=30.).contains(&self.lightning_time)
            && self.rng != 0
    }

    pub fn set_options(self, options: &mut Options) {
        options.preset = self.preset;
        options.hour = self.hour_override;
        options.day_minutes = self.day_minutes;
    }

    // The new visit starts at its authored hour. Retain the simulation time,
    // day length and random stream independently of the local clock.
    pub(crate) fn for_visit(self, climate: MissionClimate) -> Self {
        Self {
            preset: Preset::Mission,
            selected: Preset::Mission,
            hour_override: None,
            mission_hours: 0.,
            clock_hours: 0.,
            from: climate.sample(0.),
            transition: 1.,
            wetness: climate.start_wetness,
            snow_cover: 0.,
            lightning_time: 8.,
            ..self
        }
    }
}

impl Weather {
    pub(crate) fn restore_mission_checkpoint(
        &mut self,
        state: WeatherCheckpoint,
        options: &mut Options,
        climate: Option<MissionClimate>,
    ) {
        self.mission_climate = climate;
        self.initial_hour = climate.map_or(12., |climate| climate.start_hour);
        self.restore_checkpoint(state, options);
    }

    pub(crate) fn checkpoint(&self, options: &Options) -> WeatherCheckpoint {
        WeatherCheckpoint {
            preset: options.preset,
            selected: self.selected,
            hour_override: options.hour,
            day_minutes: options.day_minutes,
            elapsed: self.elapsed,
            mission_hours: self.mission_hours,
            clock_hours: self.clock_hours,
            from: self.from,
            transition: self.transition,
            wetness: self.environment.wetness,
            snow_cover: self.environment.snow_cover,
            lightning_time: self.lightning_time,
            rng: self.rng,
        }
    }

    pub(crate) fn restore_checkpoint(&mut self, state: WeatherCheckpoint, options: &mut Options) {
        state.set_options(options);
        self.selected = state.selected;
        self.clock_hours = state.clock_hours;
        self.clock_options = (options.hour, options.day_minutes);
        self.mission_hours = state.mission_hours;
        self.elapsed = state.elapsed;
        self.from = state.from;
        self.transition = state.transition;
        self.rng = state.rng;
        self.lightning_time = state.lightning_time;
        self.environment.profile = self.current_profile();
        self.environment.wetness = state.wetness;
        self.environment.snow_cover = state.snow_cover;
        self.light(options, 0.);
        // Already emitted flashes and their sounds belong to the session being
        // replaced. Keep the RNG and the time until the next strike.
        self.flash = 0.;
        self.strike = None;
        self.lightning_age = 10.;
        self.thunder_delay = None;
        self.restore_revision = self.restore_revision.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoint_resumes_a_weather_transition_and_its_clock() {
        let daylight = daylight::Daylight {
            rotation: Quat::IDENTITY,
            color: Color::WHITE,
            source: serde_json::json!({"initial_hour": 5.6}),
            tables: None,
        };
        let mut options = Options::default();
        let mut original = Weather::new(&daylight, &options, None);
        original.advance(70., &options, Vec3::ZERO);
        options.preset = Preset::Rain;
        original.advance(6., &options, Vec3::ZERO);
        let state = original.checkpoint(&options);
        assert!(state.is_valid());
        let mut restored_options = Options::default();
        let mut restored = Weather::new(&daylight, &restored_options, None);
        restored.restore_checkpoint(state, &mut restored_options);
        assert_eq!(restored_options, options);
        for seconds in [0., 6., 90.] {
            original.advance(seconds, &options, Vec3::ZERO);
            restored.advance(seconds, &restored_options, Vec3::ZERO);
            assert_eq!(
                restored.sample().clock_label(),
                original.sample().clock_label()
            );
            assert_eq!(
                restored.sample().profile.rain,
                original.sample().profile.rain
            );
            assert_eq!(restored.sample().wetness, original.sample().wetness);
        }
    }
}

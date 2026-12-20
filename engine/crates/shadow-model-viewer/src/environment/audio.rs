//! Small procedural ambience sources; no original or external recordings.
use super::*;
use bevy::audio::{AudioSink, AudioSinkPlayback, Volume};
use std::io::Cursor;
#[derive(Resource)]
pub(crate) struct Gain(pub f32);
impl Default for Gain {
    fn default() -> Self {
        Self(1.)
    }
}

/// Playback only. Absent in legacy scenes. Zero outdoors, one fully enclosed.
#[derive(Resource, Default)]
pub(crate) struct WeatherShelter(pub f32);

#[derive(Component, Clone, Copy)]
pub(super) enum Sound {
    Rain,
    Wind,
    Roof,
    Thunder { level: f32, started: f64 },
}

impl Sound {
    fn level(self, profile: &Sample, shelter: f32, master: f32) -> f32 {
        let cover = shelter.clamp(0., 1.);
        let gain = match self {
            Self::Rain => (profile.rain * 0.48 + profile.hail * 0.1) * (1. - 0.78 * cover),
            Self::Wind => (profile.wind.length() / 24.).clamp(0., 1.) * 0.5 * (1. - 0.84 * cover),
            Self::Roof => (profile.rain * 0.36 + profile.hail * 0.25) * cover,
            Self::Thunder { level, .. } => level * (1. - 0.36 * cover),
        };
        gain * master.clamp(0., 1.)
    }
}

#[derive(Resource)]
pub(super) struct WeatherAudio {
    thunder: Handle<AudioSource>,
    generation: u64,
    revision: u64,
}

const THUNDER_SECONDS: u32 = 6;

#[derive(Clone, Copy)]
enum Clip {
    Rain,
    Wind,
    Roof,
    Thunder,
}

fn source(kind: Clip) -> AudioSource {
    let rate = 24_000u32;
    let seconds = match kind {
        Clip::Thunder => THUNDER_SECONDS,
        Clip::Roof => 7,
        _ => 4,
    };
    let mut cursor = Cursor::new(Vec::new());
    {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("weather WAV buffer");
        let mut rng = 0x5a33_9171u32;
        let mut low = 0.;
        let mut lower = 0.;
        let mut drop = 0.;
        let mut board = 0.;
        let mut velocity = 0.;
        for i in 0..rate * seconds {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            let white = (rng as f32 / u32::MAX as f32) * 2. - 1.;
            let t = i as f32 / rate as f32;
            low += 0.035 * (white - low);
            lower += 0.004 * (white - lower);
            let sound = match kind {
                Clip::Rain => white * 0.12 + low * 0.8,
                Clip::Wind => (low * 0.8 + lower * 2.) * (0.65 + 0.2 * (t * 1.57).sin()),
                Clip::Roof => {
                    // Irregular impacts excite a short damped wooden resonance.
                    drop *= 0.981;
                    if white > 0.996 {
                        drop = (white - 0.996) * 250.;
                        velocity += 0.013 * drop;
                    }
                    velocity = 0.992 * velocity - 0.004 * board;
                    board += velocity;
                    board + (low - lower) * (0.33 + 1.25 * drop)
                }
                Clip::Thunder => {
                    (low * 1.6 + (t * 43.).sin() * lower * 2.5)
                        * (1. - (-t * 9.).exp())
                        * (-t * 0.65).exp()
                }
            };
            let fade = (t * 20.).min(1.) * ((seconds as f32 - t) * 20.).min(1.);
            writer
                .write_sample((sound * fade * 0.85 * 32767.).clamp(-32767., 32767.) as i16)
                .expect("weather sample");
        }
        writer.finalize().expect("weather WAV header");
    }
    AudioSource {
        bytes: cursor.into_inner().into(),
    }
}
pub(super) fn update(
    mut commands: Commands,
    weather: Option<Res<Weather>>,
    state: Option<ResMut<WeatherAudio>>,
    gain: Res<Gain>,
    shelter: Option<Res<WeatherShelter>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut sinks: Query<(Entity, &Sound, Option<&mut AudioSink>)>,
) {
    let Some(w) = weather else {
        return;
    };
    let Some(mut state) = state else {
        // Looping players retain their own strong handles until scene cleanup.
        let mut start = |role, clip| {
            commands.spawn((
                player::SceneEntity,
                role,
                AudioPlayer(sources.add(source(clip))),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            ));
        };
        start(Sound::Rain, Clip::Rain);
        start(Sound::Wind, Clip::Wind);
        if shelter.is_some() {
            start(Sound::Roof, Clip::Roof);
        }
        commands.insert_resource(WeatherAudio {
            thunder: sources.add(source(Clip::Thunder)),
            generation: w.thunder_generation,
            revision: w.restore_revision(),
        });
        return;
    };
    let cover = shelter.as_ref().map_or(0., |s| s.0);
    let profile = &w.sample().profile;
    let restored = state.revision != w.restore_revision();
    if restored {
        state.revision = w.restore_revision();
        state.generation = w.thunder_generation;
    }
    for (entity, role, sink) in &mut sinks {
        // A rumble belongs to its original scene. Bound its lifetime even
        // when no audio device created a sink. Keep the ambient loops.
        if let Sound::Thunder { started, .. } = *role
            && (restored || w.elapsed - started >= f64::from(THUNDER_SECONDS))
        {
            commands.entity(entity).try_despawn();
            continue;
        }
        let Some(mut sink) = sink else { continue };
        sink.set_volume(Volume::Linear(role.level(profile, cover, gain.0)));
        if w.paused {
            sink.pause();
        } else {
            sink.play();
        }
    }
    if state.generation != w.thunder_generation {
        state.generation = w.thunder_generation;
        if !w.paused && gain.0 > 0. {
            let rumble = Sound::Thunder {
                level: 0.9 / (1. + w.thunder_distance / 200.),
                started: w.elapsed,
            };
            commands.spawn((
                player::SceneEntity,
                rumble,
                AudioPlayer(state.thunder.clone()),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(rumble.level(profile, cover, gain.0))),
            ));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weather_mix_tracks_precipitation_and_preserves_exterior_levels_and_mute() {
        let rain = Preset::Rain.sample();
        assert_eq!(Sound::Rain.level(&rain, 0., 1.), rain.rain * 0.48);
        assert_eq!(
            Sound::Wind.level(&rain, 0., 1.),
            rain.wind.length() / 24. * 0.5
        );
        let thunder = Sound::Thunder {
            level: 0.6,
            started: 0.,
        };
        for role in [Sound::Rain, Sound::Wind, thunder] {
            let outdoors = role.level(&rain, 0., 1.);
            let entrance = role.level(&rain, 0.5, 1.);
            let indoors = role.level(&rain, 1., 1.);
            assert!(outdoors > entrance && entrance > indoors && indoors > 0.);
            assert_eq!(role.level(&rain, 1., 0.5), indoors * 0.5);
        }
        for preset in Preset::ALL {
            let p = preset.sample();
            assert_eq!(Sound::Roof.level(&p, 0., 1.), 0.);
            assert_eq!(
                Sound::Roof.level(&p, 1., 1.) > 0.,
                p.rain > 0. || p.hail > 0.
            );
            for role in [Sound::Rain, Sound::Wind, Sound::Roof, thunder] {
                assert_eq!(role.level(&p, 0.8, 0.), 0.);
                assert!((0. ..=1.).contains(&role.level(&p, 0.4, 1.)));
            }
        }
    }

    #[test]
    fn roof_loop_is_opt_in_and_thunder_expires_without_a_device_or_replay() {
        for native in [false, true] {
            let mut app = App::new();
            let mut options = Options {
                preset: Preset::Thunderstorm,
                ..default()
            };
            let weather = Weather::new(
                &daylight::Daylight {
                    rotation: Quat::IDENTITY,
                    color: Color::WHITE,
                    source: serde_json::json!({}),
                    tables: None,
                },
                &options,
                None,
            );
            let checkpoint = weather.checkpoint(&options);
            if native {
                app.insert_resource(WeatherShelter(1.));
            }
            app.init_resource::<Assets<AudioSource>>()
                .insert_resource(Gain(0.5))
                .insert_resource(weather)
                .add_systems(Update, update);
            app.update();
            let mut query = app
                .world_mut()
                .query::<(Entity, &Sound, &PlaybackSettings)>();
            let loops = query
                .iter(app.world())
                .map(|(id, _, _)| id)
                .collect::<Vec<_>>();
            assert_eq!(loops.len(), if native { 3 } else { 2 });
            assert_eq!(
                query
                    .iter(app.world())
                    .any(|(_, role, _)| matches!(role, Sound::Roof)),
                native
            );
            let strike = |app: &mut App| {
                let mut w = app.world_mut().resource_mut::<Weather>();
                w.thunder_distance = 200.;
                w.thunder_generation += 1;
            };
            strike(&mut app);
            app.update();
            app.update();
            let levels = query
                .iter(app.world())
                .filter(|(_, role, _)| matches!(role, Sound::Thunder { .. }))
                .map(|(_, _, settings)| settings.volume.to_linear())
                .collect::<Vec<_>>();
            assert_eq!(levels.len(), 1);
            assert!((levels[0] - if native { 0.144 } else { 0.225 }).abs() < 0.0001);
            app.world_mut()
                .resource_mut::<Weather>()
                .restore_checkpoint(checkpoint, &mut options);
            app.update();
            assert_eq!(query.iter(app.world()).count(), loops.len());
            app.world_mut().resource_mut::<Gain>().0 = 0.;
            strike(&mut app);
            app.update();
            app.world_mut().resource_mut::<Gain>().0 = 1.;
            app.update();
            assert_eq!(query.iter(app.world()).count(), loops.len());
            strike(&mut app);
            app.update();
            assert_eq!(query.iter(app.world()).count(), loops.len() + 1);
            app.world_mut().resource_mut::<Weather>().elapsed += 7.;
            app.update();
            assert_eq!(
                query
                    .iter(app.world())
                    .map(|(id, _, _)| id)
                    .collect::<Vec<_>>(),
                loops
            );
        }
    }

    #[test]
    fn procedural_ambience_is_valid_bounded_pcm_with_nonzero_energy() {
        for kind in [Clip::Rain, Clip::Wind, Clip::Roof, Clip::Thunder] {
            let s = source(kind);
            let mut reader = hound::WavReader::new(Cursor::new(&s.bytes)).unwrap();
            assert_eq!(reader.spec().sample_rate, 24_000);
            assert_eq!(reader.spec().channels, 1);
            let samples = reader
                .samples::<i16>()
                .map(Result::unwrap)
                .collect::<Vec<_>>();
            assert!(samples.len() >= 96_000);
            if matches!(kind, Clip::Roof) {
                assert!(samples.iter().all(|s| s.unsigned_abs() < 32_767));
                assert_eq!(samples[0], 0);
                assert!(samples.last().unwrap().unsigned_abs() < 100);
            }
            assert!(samples.iter().any(|s| s.unsigned_abs() > 100));
            assert!(samples.iter().all(|s| s.unsigned_abs() < 32768));
        }
    }
}

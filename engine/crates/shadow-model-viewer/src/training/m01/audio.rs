//! Original short CH01 effects. World sounds follow the player's listening
//! position. This playback code never emits AI perception events.
use super::landscape::{Footing, Ground};
use super::{Blockout, Squad, TacticalInput, View, interaction::Action, premises::Premises, save};
use crate::{
    environment::{Gain, Weather, WeatherPlayback, WeatherShelter, smooth},
    localization::Language,
    training::{CameraUpdate, MapCamera, Orbit},
};
use bevy::{
    audio::{AudioSinkPlayback, SpatialAudioSink, SpatialListener, SpatialScale, Volume},
    prelude::*,
    text::FontSize,
};
use serde::{Deserialize, Serialize};
use std::{
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Level {
    version: u8,
    percent: u8,
}

impl Level {
    fn read(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut bytes = Vec::new();
        match std::fs::File::open(path) {
            Ok(file) => {
                file.take(1025).read_to_end(&mut bytes)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self {
                    version: 1,
                    percent: 100,
                });
            }
            Err(e) => return Err(e.into()),
        }
        if bytes.len() > 1024 {
            return Err("Oversized volume settings".into());
        }
        let level: Self = serde_json::from_slice(&bytes)?;
        if level.version != 1 || level.percent > 100 {
            return Err("Invalid volume settings".into());
        }
        Ok(level)
    }

    fn adjust(&mut self, step: i16) -> bool {
        let value = (i16::from(self.percent) + step).clamp(0, 100) as u8;
        if value == self.percent {
            return false;
        }
        self.percent = value;
        true
    }

    fn gain(self) -> f32 {
        f32::from(self.percent) / 100.
    }
}

#[derive(Resource)]
struct VolumeControl {
    level: Level,
    path: Option<PathBuf>,
    silent: bool,
    show_until: f64,
    unsaved: bool,
}

impl VolumeControl {
    fn load(path: PathBuf, slot: &Path, silent: bool) -> Self {
        let saved = if save::same_path(&path, slot) {
            None
        } else {
            Level::read(&path).ok()
        };
        Self {
            level: saved.unwrap_or(Level {
                version: 1,
                percent: 100,
            }),
            path: saved.map(|_| path),
            silent,
            show_until: 0.,
            unsaved: false,
        }
    }

    fn adjust(&mut self, step: i16, now: f64) {
        self.show_until = now + 2.;
        if self.silent || !self.level.adjust(step) {
            return;
        }
        self.unsaved = self.path.as_ref().is_none_or(|path| {
            Level::read(path).is_err() || save::atomic_write(path, &self.level).is_err()
        });
    }
}

pub(super) fn settings_path() -> PathBuf {
    save::default_path().with_file_name("zero-mandate-audio.json")
}

pub(super) fn install(app: &mut App, slot: &Path, silent: bool) {
    let control = VolumeControl::load(settings_path(), slot, silent);
    app.insert_resource(Gain(if silent { 0. } else { control.level.gain() }))
        .insert_resource(control)
        .init_resource::<WeatherShelter>()
        .add_systems(Startup, setup.after(super::setup))
        .add_systems(
            Update,
            (volume, listen, play)
                .chain()
                .after(CameraUpdate)
                .before(WeatherPlayback),
        );
}

#[derive(Component)]
struct VolumeLabel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cue {
    Door,
    Cabinet,
    Switch,
}

impl Cue {
    const ALL: [Self; 3] = [Self::Door, Self::Cabinet, Self::Switch];

    fn changed(self, a: Premises, b: Premises) -> bool {
        match self {
            Self::Door => a.door_closed != b.door_closed,
            Self::Cabinet => a.cabinet_open != b.cabinet_open,
            Self::Switch => a.lights_off != b.lights_off,
        }
    }

    fn position(self, site: &Blockout) -> Option<Vec3> {
        let action = match self {
            Self::Door => return Some(site.door_bounds().0),
            Self::Cabinet => Action::Inventory,
            Self::Switch => Action::Lease,
        };
        site.objects
            .iter()
            .find(|o| o.action == action)
            .map(|o| o.centre)
    }

    // Damped wood or metal resonance, sliding noise and two short impacts.
    fn source(self) -> AudioSource {
        use std::f32::consts::{PI, TAU};
        let (length, pitch, friction, decay) = match self {
            Self::Door => (0.62, 116., 0.23, 23.),
            Self::Cabinet => (0.35, 267., 0.14, 36.),
            Self::Switch => (0.082, 1340., 0., 143.),
        };
        let mut seed = 0x67ab_ca31u32;
        let mut filtered = 0.;
        pcm(length, |t| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = (seed as i32) as f32 / i32::MAX as f32;
            filtered += 0.17 * (noise - filtered);
            let hit = |u: f32| {
                if u < 0. {
                    0.
                } else {
                    let angle = TAU * pitch * u;
                    let body = angle.sin() * 0.48 + (angle * 2.31).sin() * 0.17;
                    (body + noise * 0.26 * (-u * 125.).exp()) * (-u * decay).exp()
                }
            };
            let slide =
                friction * filtered * (PI * t / length).sin() * (0.8 + 0.2 * (121. * t).sin());
            slide + 0.68 * hit(t) + hit(t - length * 0.77)
        })
    }
}

fn pcm(length: f32, mut waveform: impl FnMut(f32) -> f32) -> AudioSource {
    const RATE: u32 = 24_000;
    let mut cursor = Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("in-memory CH01 WAV");
    for i in 0..(RATE as f32 * length) as u32 {
        let t = i as f32 / RATE as f32;
        let fade = ((length - t) * 160.).min(1.) * (t * 1800.).min(1.);
        let sample = waveform(t) * fade;
        writer
            .write_sample((sample * 28_000.).clamp(-32767., 32767.) as i16)
            .expect("effect PCM");
    }
    writer.finalize().expect("effect WAV header");
    AudioSource {
        bytes: cursor.into_inner().into(),
    }
}

impl Ground {
    const ALL: [Self; 9] = [
        Self::Boards,
        Self::Rug,
        Self::Asphalt,
        Self::Stone,
        Self::Gravel,
        Self::Trail,
        Self::Grass,
        Self::Mud,
        Self::Snow,
    ];
}

// Original sole impact, toe roll and granular scuff. These are internal
// mix values, independent of gameplay hearing and weather simulation.
fn footstep(ground: Ground, variant: usize) -> AudioSource {
    use std::f32::consts::TAU;
    let (pitch, resonance, grit, filter, decay) = match ground {
        Ground::Boards => (157., 0.39, 0.12, 0.65, 29.),
        Ground::Rug => (89., 0.19, 0.17, 0.11, 54.),
        Ground::Asphalt => (109., 0.32, 0.44, 0.54, 53.),
        Ground::Stone => (234., 0.38, 0.30, 0.74, 43.),
        Ground::Gravel => (114., 0.21, 0.74, 0.79, 55.),
        Ground::Trail => (86., 0.28, 0.39, 0.35, 52.),
        Ground::Grass => (76., 0.16, 0.45, 0.32, 65.),
        Ground::Mud => (64., 0.30, 0.65, 0.18, 40.),
        Ground::Snow => (95., 0.15, 0.62, 0.44, 70.),
    };
    let pitch = pitch * [0.96, 1.04, 1.0][variant];
    let roll = [0.065, 0.081, 0.074][variant];
    let mut seed = 0xa121_467bu32 ^ ((variant as u32 + 1) * 913) ^ ((ground as u32) * 173);
    let mut low = 0.;
    let mut crunch = 0.;
    pcm(0.28, |t| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed as i32) as f32 / i32::MAX as f32;
        low += filter * (noise - low);
        crunch *= 0.987;
        if noise > 0.994 {
            crunch = 1.;
        }
        let impact = |u: f32| {
            if u < 0. {
                return 0.;
            }
            let phase = TAU * pitch * u;
            let tone = phase.sin() + 0.33 * (2.76 * phase).sin();
            let attack = (u * 1250.).min(1.);
            attack * ((resonance * tone + 0.17 * noise) * (-u * decay).exp())
        };
        let scuff = (0.3 + crunch) * grit * low * (t * 50.).min(1.) * (-t * 11.).exp();
        impact(t) + 0.56 * impact(t - roll) + scuff
    })
}

#[derive(Resource)]
struct Bank {
    fixtures: [(Cue, Handle<AudioSource>); 3],
    steps: [(Ground, [Handle<AudioSource>; 3]); 9],
    footing: Footing,
}

impl Bank {
    fn new(site: &Blockout, sources: &mut Assets<AudioSource>) -> Self {
        Self {
            fixtures: Cue::ALL.map(|cue| (cue, sources.add(cue.source()))),
            steps: Ground::ALL.map(|material| {
                (
                    material,
                    std::array::from_fn(|variant| sources.add(footstep(material, variant))),
                )
            }),
            footing: Footing::new(site),
        }
    }
}

fn setup(
    mut commands: Commands,
    site: Res<Blockout>,
    mut sources: ResMut<Assets<AudioSource>>,
    camera: Single<Entity, With<MapCamera>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    commands.insert_resource(Bank::new(&site, &mut sources));
    commands.spawn((SpatialListener::new(0.42), Transform::default()));
    let font = fonts.add(Font::from_bytes(
        include_bytes!("../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf").to_vec(),
    ));
    commands.spawn((
        VolumeLabel,
        UiTargetCamera(*camera),
        GlobalZIndex(95),
        Node {
            position_type: PositionType::Absolute,
            right: px(20),
            top: px(20),
            padding: UiRect::axes(px(15), px(9)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.045, 0.081, 0.077, 0.92)),
        Text::default(),
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(16.),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.91, 0.82)),
    ));
}

#[allow(clippy::too_many_arguments)]
fn volume(
    mut control: ResMut<VolumeControl>,
    mut gain: ResMut<Gain>,
    squad: Res<Squad>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    language: Res<Language>,
    time: Res<Time>,
    mut label: Single<(&mut Text, &mut Node), With<VolumeLabel>>,
) {
    let now = time.elapsed_secs_f64();
    let step =
        i16::from(keys.just_pressed(KeyCode::Equal)) - i16::from(keys.just_pressed(KeyCode::Minus));
    if step != 0 && window.focused && !control.silent {
        control.adjust(step * 10, now);
        gain.0 = control.level.gain();
    }
    let show = squad.view == View::Menu || control.show_until > now;
    let (text, node) = &mut *label;
    let target = if show { Display::Flex } else { Display::None };
    if node.display != target {
        node.display = target;
    }
    if show {
        let ru = *language == Language::Russian;
        let title = if ru { "Громкость" } else { "Volume" };
        let error = match (control.unsaved, ru) {
            (true, true) => "   ·   не сохранено",
            (true, false) => "   ·   unsaved",
            _ => "",
        };
        text.set_if_neq(Text::new(format!(
            "− / +    {title}   {}%{error}",
            control.level.percent
        )));
    }
}

// The tactical listener is projected onto the viewed ground. Hiding a wall
// or the roof for visibility does not open the actual building.
fn shelter_at(site: &Blockout, point: Vec3) -> f32 {
    let inset = (site.size * 0.5 - (point - site.centre).xz().abs()).min_element();
    let cover = smooth(0., 0.75, inset);
    if site.door_closed || cover == 0. {
        return cover;
    }
    let (door, size) = site.door_bounds();
    let offset = (point - door).xz().abs();
    let aperture = Vec2::new(offset.x, (offset.y - size.z * 0.5).max(0.));
    // The open doorway admits more of the outdoor mix near its threshold.
    let leak = 0.72 / (1. + aperture.length_squared() / (size.z * size.z));
    cover * (1. - leak)
}

#[allow(clippy::too_many_arguments)]
fn listen(
    squad: Res<Squad>,
    input: Res<TacticalInput>,
    orbit: Res<Orbit>,
    time: Res<Time>,
    mut listener: Single<&mut Transform, With<SpatialListener>>,
    site: Res<Blockout>,
    weather: Res<Weather>,
    mut shelter: ResMut<WeatherShelter>,
    mut revision: Local<Option<u64>>,
) {
    let point = input
        .direct_actor()
        .and_then(|i| squad.members.get(i))
        .map_or(orbit.target, |m| m.actor.camera_target());
    let rotation = Quat::from_rotation_y(orbit.yaw);
    // Zoom should not lift the listener into the sky. Snap after a large
    // relocation and smooth normal panning and control changes.
    let restored = revision.replace(weather.restore_revision()) != Some(weather.restore_revision());
    let alpha = if restored || listener.translation.distance_squared(point) > 24. * 24. {
        1.
    } else {
        1. - (-14. * time.delta_secs()).exp()
    };
    listener.translation = listener.translation.lerp(point, alpha);
    listener.rotation = listener.rotation.slerp(rotation, alpha);
    let target = shelter_at(&site, listener.translation);
    if restored {
        shelter.0 = target;
    } else if !squad.frozen() {
        shelter.0 += (target - shelter.0) * (1. - (-6. * time.delta_secs()).exp());
    }
}

#[derive(Component)]
struct Playing {
    remaining: f32,
    level: f32,
}

fn emit(
    commands: &mut Commands,
    position: Vec3,
    source: &Handle<AudioSource>,
    level: f32,
    master: f32,
) {
    commands.spawn((
        Playing {
            remaining: 2.,
            level,
        },
        Transform::from_translation(position),
        AudioPlayer(source.clone()),
        PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(0.27))
            .with_volume(Volume::Linear(level * master)),
    ));
}

#[derive(Default)]
struct Changes(Option<Premises>);

impl Changes {
    fn observe(
        &mut self,
        current: Premises,
        reset: bool,
        paused: bool,
    ) -> impl Iterator<Item = Cue> {
        let previous = self.0.replace(current);
        Cue::ALL.into_iter().filter(move |cue| {
            !reset && !paused && previous.is_some_and(|old| cue.changed(old, current))
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut commands: Commands,
    squad: Res<Squad>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    bank: Res<Bank>,
    site: Res<Blockout>,
    gain: Res<Gain>,
    mut changes: Local<Changes>,
    mut playing: Query<(Entity, &mut Playing, Option<&mut SpatialAudioSink>)>,
    mut was_menu: Local<bool>,
    weather: Option<Res<Weather>>,
) {
    let paused = squad.frozen();
    let reset = *was_menu || keys.any_just_pressed([KeyCode::F9, KeyCode::KeyV, KeyCode::Home]);
    *was_menu = squad.view == View::Menu;
    let mut active = 0;
    for (id, mut voice, sink) in &mut playing {
        // Also retire entities if the audio backend cannot create a sink.
        if !paused {
            voice.remaining -= time.delta_secs();
        }
        if reset || voice.remaining <= 0. {
            commands.entity(id).try_despawn();
            continue;
        }
        active += 1;
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(voice.level * gain.0));
            if paused {
                sink.pause();
            } else if sink.is_paused() {
                sink.play();
            }
        }
    }
    for cue in changes.observe(squad.premises, reset, paused) {
        if gain.0 <= 0. {
            continue;
        }
        let Some(position) = cue.position(&site) else {
            continue;
        };
        let Some((_, source)) = bank.fixtures.iter().find(|(kind, _)| *kind == cue) else {
            continue;
        };
        emit(&mut commands, position, source, 0.66, gain.0);
        active += 1;
    }
    if paused || reset || gain.0 <= 0. {
        return;
    }
    let (wetness, snow) = weather
        .as_ref()
        .map_or((0., 0.), |w| w.sample().ground_conditions());
    // Reserve headroom for fixture sounds and bound the device-free path.
    for contact in squad
        .members
        .iter()
        .filter_map(|m| m.stride.contact)
        .take(16_usize.saturating_sub(active))
    {
        let ground = bank.footing.at(&site, contact.position, wetness, snow);
        if let Some((_, clips)) = bank.steps.iter().find(|(m, _)| *m == ground) {
            emit(
                &mut commands,
                contact.position,
                &clips[contact.variant],
                contact.level,
                gain.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{BUNDLED_LAYOUT, BUNDLED_TERRAIN, decode};
    use super::*;
    use std::fs;

    #[test]
    fn entrance_leak_follows_door_width_and_distance_independently_of_zoom() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let mut site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let door = site.door_bounds().0;
        let near = door - Vec3::X;
        assert_eq!(shelter_at(&site, door + Vec3::X), 0.);
        assert_eq!(shelter_at(&site, door), 0.);
        let open = shelter_at(&site, near);
        assert!(open > 0. && open < 0.6);
        assert!(shelter_at(&site, near + Vec3::Z * 2.5) > open);
        assert!(shelter_at(&site, site.centre) > open);
        assert_eq!(shelter_at(&site, near + Vec3::Y * 100.), open);
        site.door_closed = true;
        assert_eq!(shelter_at(&site, near), 1.);
        assert_eq!(shelter_at(&site, door + Vec3::X), 0.);
    }

    #[test]
    fn listener_crossfades_in_direct_and_tactical_views_and_resets_after_load() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let door = site.door_bounds().0;
        let near = door - Vec3::X;
        let outside = door + Vec3::X * 2.;
        let mut options = crate::environment::Options::default();
        let weather = Weather::new(
            &crate::daylight::Daylight {
                rotation: Quat::IDENTITY,
                color: Color::WHITE,
                source: serde_json::json!({}),
                tables: None,
            },
            &options,
            site.climate,
        );
        let saved = weather.checkpoint(&options);
        let mut squad = Squad::new([crate::player::tests::player()]);
        squad.members[0].actor.position = near;
        let mut direct = TacticalInput::default();
        let mut orbit = crate::training::player_view(outside);
        direct.set_direct(Some(0), &mut squad, &mut orbit);
        orbit.target = outside;
        let mut app = App::new();
        app.insert_resource(squad)
            .insert_resource(orbit)
            .insert_resource(site)
            .insert_resource(weather)
            .init_resource::<WeatherShelter>()
            .init_resource::<TacticalInput>()
            .init_resource::<Time>()
            .add_systems(Update, listen);
        app.world_mut()
            .spawn((SpatialListener::new(0.42), Transform::default()));
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1. / 60.));
        let cover = |app: &App| app.world().resource::<WeatherShelter>().0;
        app.update();
        assert_eq!(cover(&app), 0.);
        app.insert_resource(direct);
        for _ in 0..90 {
            app.update();
        }
        let open = cover(&app);
        assert!((0.3..0.6).contains(&open));
        app.world_mut().resource_mut::<Squad>().paused = true;
        app.world_mut().resource_mut::<Blockout>().door_closed = true;
        app.update();
        assert_eq!(cover(&app), open);
        app.world_mut().resource_mut::<Squad>().paused = false;
        app.update();
        assert!(cover(&app) > open && cover(&app) < open + 0.1);
        for _ in 0..90 {
            app.update();
        }
        assert!(cover(&app) > 0.999);
        app.insert_resource(TacticalInput::default());
        app.update();
        assert!(cover(&app) > 0.9);
        app.world_mut()
            .resource_mut::<Weather>()
            .restore_checkpoint(saved, &mut options);
        app.update();
        assert_eq!(cover(&app), 0.);
        let current = app.world().resource::<Weather>().checkpoint(&options);
        assert_eq!(
            serde_json::to_value(saved).unwrap(),
            serde_json::to_value(current).unwrap()
        );
    }

    #[test]
    fn original_effects_are_short_bounded_pcm_with_quiet_edges() {
        let mut lengths = std::collections::BTreeSet::new();
        for cue in Cue::ALL {
            let source = cue.source();
            let mut wave = hound::WavReader::new(Cursor::new(source.bytes.as_ref())).unwrap();
            assert_eq!(wave.spec().channels, 1);
            assert_eq!(wave.spec().sample_rate, 24_000);
            let data = wave
                .samples::<i16>()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            assert!(lengths.insert(data.len()));
            assert!(data.len() < 24_000);
            assert!(data.iter().all(|s| s.unsigned_abs() < 32_767));
            assert!(data.iter().any(|s| s.unsigned_abs() > 2_000));
            assert_eq!(data[0], 0);
            assert!(data.last().unwrap().unsigned_abs() < 100);
        }
    }

    #[test]
    fn every_surface_has_three_unique_clean_footsteps() {
        let mut clips = std::collections::BTreeSet::new();
        for surface in Ground::ALL {
            for variant in 0..3 {
                let source = footstep(surface, variant);
                let mut wave = hound::WavReader::new(Cursor::new(source.bytes.as_ref())).unwrap();
                assert_eq!(wave.spec().channels, 1);
                assert_eq!(wave.spec().sample_rate, 24_000);
                let samples = wave
                    .samples::<i16>()
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap();
                assert!(samples.len() < 12_000);
                assert!(
                    samples.iter().all(|s| s.unsigned_abs() < 32_767),
                    "{surface:?} {variant}"
                );
                assert!(samples.iter().any(|s| s.unsigned_abs() > 2_000));
                assert_eq!(samples[0], 0);
                assert!(samples.last().unwrap().unsigned_abs() < 100);
                assert!(clips.insert(samples));
            }
        }
    }

    #[test]
    fn rug_contact_uses_spatial_gain_and_does_not_replay_on_resume_or_load() {
        use super::super::footsteps::Contact;
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let contact = Contact {
            position: site.centre,
            variant: 2,
            level: 0.36,
        };
        let bank = Bank::new(&site, &mut Assets::default());
        let expected = bank
            .steps
            .iter()
            .find(|(m, _)| *m == Ground::Rug)
            .unwrap()
            .1[2]
            .clone();
        let mut squad = Squad::new([crate::player::tests::player()]);
        squad.members[0].stride.contact = Some(contact);
        let mut app = App::new();
        app.insert_resource(bank)
            .insert_resource(site)
            .insert_resource(squad)
            .insert_resource(Gain(0.5))
            .init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, play);
        app.update();
        let mut query = app
            .world_mut()
            .query_filtered::<(&Transform, &PlaybackSettings, &AudioPlayer), With<Playing>>();
        let (pose, settings, player) = query.single(app.world()).unwrap();
        assert!(settings.spatial);
        assert_eq!(settings.volume.to_linear(), 0.18);
        assert_eq!(pose.translation, contact.position);
        assert_eq!(player.0, expected);
        {
            let mut squad = app.world_mut().resource_mut::<Squad>();
            squad.paused = true;
            squad.step(&grid, None, None, 1. / 60.);
            assert!(squad.members[0].stride.contact.is_none());
        }
        app.update();
        app.world_mut().resource_mut::<Squad>().paused = false;
        app.update();
        assert_eq!(query.iter(app.world()).count(), 1);
        app.world_mut().resource_mut::<Squad>().members[0]
            .stride
            .contact = Some(contact);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F9);
        app.update();
        assert_eq!(query.iter(app.world()).count(), 0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut().resource_mut::<Gain>().0 = 0.;
        app.update();
        assert_eq!(query.iter(app.world()).count(), 0);
    }

    #[test]
    fn events_only_follow_new_changes_in_a_live_session() {
        let mut log = Changes::default();
        let mut state = Premises::default();
        assert_eq!(log.observe(state, false, false).count(), 0);
        state.cabinet_open = true;
        assert_eq!(
            log.observe(state, false, false).collect::<Vec<_>>(),
            [Cue::Cabinet]
        );
        assert_eq!(log.observe(state, false, false).count(), 0);
        state.lights_off = true;
        assert_eq!(
            log.observe(state, false, false).collect::<Vec<_>>(),
            [Cue::Switch]
        );
        state.door_closed = true;
        assert_eq!(log.observe(state, false, true).count(), 0);
        assert_eq!(log.observe(state, false, false).count(), 0);
        assert_eq!(log.observe(Premises::default(), true, false).count(), 0);
        assert_eq!(log.observe(Premises::default(), false, false).count(), 0);
    }

    #[test]
    fn audio_levels_persist_without_writing_during_capture_or_over_damaged_settings() {
        let dir = std::env::temp_dir().join(format!("zm-audio-{}", std::process::id()));
        let path = dir.join("level.json");
        let slot = dir.join("slot.json");
        let mut control = VolumeControl::load(path.clone(), &slot, false);
        assert_eq!(control.level.percent, 100);
        for _ in 0..11 {
            control.adjust(-10, 1.);
        }
        assert_eq!(Level::read(&path).unwrap().percent, 0);
        control.adjust(10, 2.);
        let mut screenshot = VolumeControl::load(path.clone(), &slot, true);
        assert_eq!(screenshot.level.percent, 10);
        screenshot.adjust(10, 3.);
        VolumeControl::load(path.clone(), &path, false).adjust(-10, 3.);
        assert_eq!(Level::read(&path).unwrap().percent, 10);
        for bad in [
            r#"{"version":1,"percent":101}"#,
            r#"{"version":2,"percent":60}"#,
            "truncated",
        ] {
            fs::write(&path, bad).unwrap();
            let mut invalid = VolumeControl::load(path.clone(), &slot, false);
            invalid.adjust(-10, 3.);
            assert!(invalid.unsaved);
            assert_eq!(fs::read_to_string(&path).unwrap(), bad);
        }
        fs::remove_file(&path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn key_changes_update_the_shared_gain_and_visible_percentage() {
        let mut app = App::new();
        let path = std::env::temp_dir().join(format!("zm-level-{}.json", std::process::id()));
        app.insert_resource(Squad::new([crate::player::tests::player()]))
            .insert_resource(VolumeControl::load(
                path.clone(),
                Path::new("slot.json"),
                false,
            ))
            .insert_resource(Gain(1.))
            .insert_resource(Language::Russian)
            .init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, volume);
        app.world_mut().spawn(Window {
            focused: true,
            ..default()
        });
        let label = app
            .world_mut()
            .spawn((VolumeLabel, Text::default(), Node::default()))
            .id();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Minus);
        app.update();
        assert_eq!(
            app.world().get::<Text>(label).unwrap().0,
            "− / +    Громкость   90%"
        );
        assert_eq!(app.world().resource::<Gain>().0, 0.9);
        assert_eq!(Level::read(&path).unwrap().percent, 90);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::Equal);
        app.update();
        assert_eq!(app.world().resource::<Gain>().0, 1.);
        assert_eq!(Level::read(&path).unwrap().percent, 100);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn door_has_one_spatial_voice_and_cleans_up_even_without_a_device() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let door = site.door_bounds().0;
        let mut app = App::new();
        app.insert_resource(Bank::new(&site, &mut Assets::default()))
            .insert_resource(site)
            .insert_resource(Squad::new([crate::player::tests::player()]))
            .insert_resource(Gain(0.5))
            .init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, play);
        app.update();
        app.world_mut().resource_mut::<Squad>().premises.door_closed = true;
        app.update();
        app.update();
        let mut query = app
            .world_mut()
            .query_filtered::<(&Transform, &PlaybackSettings), With<Playing>>();
        let (pose, settings) = query.single(app.world()).unwrap();
        assert!(settings.spatial);
        assert_eq!(pose.translation, door);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(3));
        app.update();
        assert_eq!(query.iter(app.world()).count(), 0);
        app.world_mut().resource_mut::<Gain>().0 = 0.;
        app.world_mut().resource_mut::<Squad>().premises.door_closed = false;
        app.update();
        assert_eq!(query.iter(app.world()).count(), 0);
    }
}

//! A local checkpoint for the current M01 scene.
use super::{Blockout, Squad, TacticalInput, mission::Progress};
use crate::{
    environment::{Options, Weather, WeatherCheckpoint},
    map_scene::WORLD_SCALE,
    player,
    stance::Posture,
    training::{Orbit, Preview},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use shadow_formats::TerrainGrid;
use shadow_model_viewer::campaign::CharacterId;
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

mod campaign_file;

pub(super) fn campaign_path(config: &crate::training::Config) -> PathBuf {
    config
        .campaign_file
        .clone()
        .unwrap_or_else(|| campaign_file_path("zero-mandate.json"))
}

pub(super) fn same_path(left: &Path, right: &Path) -> bool {
    fn resolve(path: &Path) -> Option<PathBuf> {
        path.canonicalize().ok().or_else(|| {
            let path = std::path::absolute(path).ok()?;
            Some(path.parent()?.canonicalize().ok()?.join(path.file_name()?))
        })
    }
    left == right
        || resolve(left)
            .zip(resolve(right))
            .is_some_and(|(a, b)| a == b)
}

pub(super) fn load(
    path: &Path,
    squad: &mut Squad,
    orbit: &mut Orbit,
    site: &Blockout,
    grid: &TerrainGrid,
) -> SaveResult<WeatherCheckpoint> {
    if squad.campaign.is_some() {
        return campaign_file::load(path, squad, orbit, site, grid);
    }
    let mut scene = Checkpoint::read(path)?;
    scene.restore(squad, orbit, site, grid)?;
    Ok(scene.weather)
}

const FORMAT: &str = "opensc-m01-checkpoint";
const VERSION: u32 = 1;
const MAX_BYTES: u64 = 65_536;
static TEMP_NUMBER: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Checkpoint {
    format: String,
    version: u32,
    #[serde(default)]
    full_map: bool,
    mission: Progress,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    premises: Option<super::premises::Premises>,
    members: Vec<MemberState>,
    commander: usize,
    selection: Selection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    party: Option<Vec<CharacterId>>,
    following: Option<usize>,
    trail: Vec<[f32; 3]>,
    paused: bool,
    camera: CameraState,
    pub weather: WeatherCheckpoint,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct MemberState {
    name: String,
    position: [f32; 3],
    heading: f32,
    posture: Posture,
    destination: Option<[f32; 3]>,
    running: bool,
    queued: Vec<[f32; 3]>,
    interaction: Option<String>,
    in_formation: bool,
    follow_target: Option<[f32; 3]>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CameraState {
    target: [f32; 3],
    yaw: f32,
    pitch: f32,
    distance: f32,
}

// Preserve the numeric selection in OpenSC's version 1 scene format.
#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum Selection {
    Legacy(u8),
    Party(Vec<bool>),
}

type SaveResult<T> = Result<T, Box<dyn Error>>;

impl Checkpoint {
    pub fn capture(
        squad: &Squad,
        orbit: &Orbit,
        site: &Blockout,
        weather: WeatherCheckpoint,
        direct: Option<usize>,
    ) -> Self {
        Self {
            format: FORMAT.into(),
            version: VERSION,
            full_map: site.landscape.is_some(),
            mission: squad.mission.clone(),
            premises: squad.campaign.as_ref().map(|_| squad.premises),
            members: squad
                .members
                .iter()
                .enumerate()
                .map(|(index, member)| {
                    let actor = &member.actor;
                    let destination = if direct == Some(index) {
                        None
                    } else {
                        actor.destination
                    };
                    MemberState {
                        name: actor.name.clone(),
                        position: actor.position.to_array(),
                        heading: actor.heading,
                        posture: actor.posture,
                        destination: destination.map(|p| p.to_array()),
                        running: actor.running,
                        queued: member.queued.iter().map(|p| p.to_array()).collect(),
                        interaction: member.interaction.map(|i| site.objects[i].id.clone()),
                        in_formation: member.in_formation,
                        follow_target: member.follow_target.map(|p| p.to_array()),
                    }
                })
                .collect(),
            commander: squad.commander,
            party: squad.members.iter().map(|m| m.character).collect(),
            selection: if squad.campaign.is_some() {
                Selection::Party(squad.actors().map(|a| a.selected).collect())
            } else {
                Selection::Legacy(squad.mask())
            },
            following: squad.following,
            trail: squad.trail.iter().map(|p| p.to_array()).collect(),
            paused: squad.paused,
            camera: CameraState {
                target: orbit.target.to_array(),
                yaw: orbit.yaw,
                pitch: orbit.pitch,
                distance: orbit.distance,
            },
            weather,
        }
    }

    pub fn read(path: &Path) -> SaveResult<Self> {
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("M01 checkpoint is too large".into());
        }
        let checkpoint: Self = serde_json::from_slice(&bytes)?;
        if checkpoint.format != FORMAT || checkpoint.version != VERSION {
            return Err("unsupported M01 checkpoint format or version".into());
        }
        Ok(checkpoint)
    }

    pub fn write(&self, path: &Path) -> SaveResult<()> {
        match Self::read(path) {
            Ok(_) => {}
            Err(error) if missing(error.as_ref()) => {}
            Err(error) => return Err(format!("cannot replace the existing file: {error}").into()),
        }
        atomic_write(path, self)
    }

    pub fn store(
        self,
        path: &Path,
        squad: &Squad,
        site: &Blockout,
        grid: &TerrainGrid,
    ) -> SaveResult<()> {
        self.validate(squad, site, grid)?;
        if let Some(session) = &squad.campaign {
            campaign_file::store(path, self, session)
        } else {
            self.write(path)
        }
    }

    // Version 1 saves used the southwest corner of the 1 km survey. Translate
    // all spatial state together before validating it against the new terrain.
    fn align_map(&mut self, full_map: bool) {
        if self.full_map == full_map {
            return;
        }
        let delta = if full_map {
            super::landscape::OFFSET
        } else {
            -super::landscape::OFFSET
        };
        let shift = |point: &mut [f32; 3]| {
            point[0] += delta;
            point[2] -= delta;
        };
        for member in &mut self.members {
            shift(&mut member.position);
            for p in member
                .queued
                .iter_mut()
                .chain(&mut member.destination)
                .chain(&mut member.follow_target)
            {
                shift(p);
            }
        }
        for p in &mut self.trail {
            shift(p);
        }
        shift(&mut self.camera.target);
        self.full_map = full_map;
    }

    pub fn restore(
        &mut self,
        squad: &mut Squad,
        orbit: &mut Orbit,
        site: &Blockout,
        grid: &TerrainGrid,
    ) -> SaveResult<()> {
        self.align_map(site.landscape.is_some());
        // A checkpoint on a former ridge can be several metres above the
        // new ground. Only migrate an actual previous surface hit. Keep
        // normal height, obstacle and water checks on the resulting pose.
        if let Some(previous) = &site.previous_ground {
            for member in &mut self.members {
                let p = Vec3::from_array(member.position);
                if let Some(old) = player::surface(previous, p)
                    && (old - p.y).abs() < 0.005
                    && let Some(h) = player::surface(grid, p)
                {
                    member.position[1] = h;
                }
            }
        }
        let points = self.validate(squad, site, grid)?;
        for ((member, saved), (position, interaction)) in
            squad.members.iter_mut().zip(&self.members).zip(points)
        {
            member.clear_orders();
            member.stride.clear();
            let actor = &mut member.actor;
            actor.reset_spawn();
            actor.position = position;
            actor.heading = saved.heading;
            actor.posture = saved.posture;
            actor.running = saved.running;
            actor.playback.select(&actor.clips, actor.idle_clip());
            actor.playback.reset(&actor.clips);
            if let Some(destination) = saved.destination {
                actor.order(grid, Vec3::from_array(destination), saved.running);
            }
            member.queued = saved.queued.iter().copied().map(Vec3::from_array).collect();
            member.interaction = interaction;
            member.in_formation = saved.in_formation;
            member.follow_target = saved.follow_target.map(Vec3::from_array);
        }
        squad.commander = self.commander;
        match &self.selection {
            Selection::Legacy(mask) => squad.select(*mask),
            Selection::Party(flags) => squad.select_where(|i, _| flags[i]),
        }
        squad.following = self.following;
        squad.trail = self.trail.iter().copied().map(Vec3::from_array).collect();
        squad.mission = self.mission.clone();
        squad.premises = self.premises.unwrap_or_default();
        squad.paused = self.paused;
        squad.feedback = None;
        *orbit = Orbit {
            target: Vec3::from_array(self.camera.target),
            yaw: self.camera.yaw,
            pitch: self.camera.pitch,
            distance: self.camera.distance,
        };
        Ok(())
    }

    fn validate(
        &self,
        squad: &Squad,
        site: &Blockout,
        grid: &TerrainGrid,
    ) -> SaveResult<Vec<(Vec3, Option<usize>)>> {
        let count = squad.members.len();
        let in_map = |point| {
            let point = Vec3::from_array(point);
            point.is_finite() && player::surface(grid, point).is_some()
        };
        let max_distance = grid.extent().into_iter().fold(0., f32::max) * WORLD_SCALE * 3.;
        if !site.has_chapter()
            || self.members.len() != count
            || self.commander >= count
            || !match &self.selection {
                Selection::Legacy(mask) => {
                    self.party.is_none()
                        && squad.campaign.is_none()
                        && count <= 8
                        && (*mask as usize) < 1 << count
                }
                Selection::Party(flags) => {
                    flags.len() == count
                        && squad.campaign.is_some()
                        && self.party.as_ref().is_some_and(|ids| {
                            ids.iter()
                                .copied()
                                .map(Some)
                                .eq(squad.members.iter().map(|m| m.character))
                        })
                }
            }
            || self.following.is_some_and(|index| index >= count)
            || self.trail.len() > 96
            || !self.trail.iter().copied().all(in_map)
            || !Vec3::from_array(self.camera.target).is_finite()
            || !self.camera.yaw.is_finite()
            || !(0.08..=1.5).contains(&self.camera.pitch)
            || !(0.1..=max_distance.max(10_000.)).contains(&self.camera.distance)
            || !self.mission.is_valid()
            || self.premises.is_some() != squad.campaign.is_some()
            || self.premises.is_some_and(|p| !p.valid(&self.mission))
            || self.mission.revisiting() && site.revisit.is_none()
            || !self.weather.is_valid()
        {
            return Err("invalid M01 checkpoint".into());
        }
        self.members
            .iter()
            .zip(&squad.members)
            .enumerate()
            .map(|(index, (saved, member))| {
                let position = Vec3::from_array(saved.position);
                let ground =
                    player::surface(grid, position).ok_or("checkpoint soldier is outside M01")?;
                let position = position.with_y(ground);
                let height = member.actor.body_height() * [1.0, 0.65, 0.25][saved.posture.index()];
                if saved.name != member.actor.name
                    || !saved.heading.is_finite()
                    || !(0. ..=0.5).contains(&(saved.position[1] - ground).abs())
                    || !site.free_with_door(
                        position,
                        height,
                        self.premises.is_some_and(|p| p.door_closed),
                    )
                    || saved.queued.len() > 16
                    || !saved.queued.iter().copied().all(in_map)
                    || saved.destination.is_some_and(|point| !in_map(point))
                    || saved.follow_target.is_some_and(|point| !in_map(point))
                    || index == self.commander && saved.in_formation
                {
                    return Err("invalid soldier or order in the M01 checkpoint".into());
                }
                let interaction = saved
                    .interaction
                    .as_ref()
                    .map(|id| {
                        site.objects
                            .iter()
                            .position(|object| &object.id == id)
                            .ok_or("checkpoint interaction object no longer exists")
                    })
                    .transpose()?;
                Ok((position, interaction))
            })
            .collect()
    }
}

pub(super) fn atomic_write(path: &Path, data: &impl Serialize) -> SaveResult<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut name = path.file_name().ok_or("invalid save path")?.to_os_string();
    name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        TEMP_NUMBER.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = parent.join(name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = (|| -> SaveResult<()> {
        serde_json::to_writer_pretty(&mut file, data)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn missing(error: &(dyn Error + 'static)) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == io::ErrorKind::NotFound)
}

pub(super) fn campaign_file_path(name: &str) -> PathBuf {
    if let Some(root) = std::env::var_os("ZERO_MANDATE_HOME") {
        return PathBuf::from(root).join("game").join(name);
    }
    let legacy = default_path().with_file_name(name);
    // Development builds stored only these two native files alongside
    // OpenSC. Keep existing saves discoverable and explicit test profiles isolated.
    if std::env::var_os("OPENSC_HOME").is_some() || legacy.is_file() {
        return legacy;
    }
    let folder = if cfg!(any(windows, target_os = "macos")) {
        "Zero Mandate"
    } else {
        "zero-mandate"
    };
    profile_dir(folder).join("game").join(name)
}

pub(super) fn default_path() -> PathBuf {
    let root = std::env::var_os("OPENSC_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            profile_dir(if cfg!(any(windows, target_os = "macos")) {
                "OpenSC"
            } else {
                "opensc"
            })
        });
    root.join("game/m01-checkpoint.json")
}

fn profile_dir(folder: &str) -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support").join(folder)
    } else if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or(home)
            .join(folder)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"))
            .join(folder)
    }
}

#[derive(Resource)]
pub(super) struct Slot {
    pub path: PathBuf,
    pub notice: Option<Notice>,
}

#[derive(Clone, Copy)]
pub(super) enum Notice {
    Saved,
    Loaded,
    Missing,
    SaveFailed,
    LoadFailed,
}

impl Notice {
    pub fn text(self, russian: bool) -> &'static str {
        match (self, russian) {
            (Self::Saved, true) => "Глава сохранена.",
            (Self::Loaded, true) => "Глава загружена.",
            (Self::Missing, true) => "Сохранение пока отсутствует.",
            (Self::SaveFailed, true) => "Не удалось сохранить главу.",
            (Self::LoadFailed, true) => "Не удалось загрузить сохранение.",
            (Self::Saved, false) => "Chapter saved.",
            (Self::Loaded, false) => "Chapter loaded.",
            (Self::Missing, false) => "No checkpoint yet.",
            (Self::SaveFailed, false) => "Could not save the chapter.",
            (Self::LoadFailed, false) => "Could not load the checkpoint.",
        }
    }
}

#[derive(Resource)]
pub(super) struct StartupWeather(pub WeatherCheckpoint);

pub(super) fn restore_startup_weather(
    mut commands: Commands,
    saved: Res<StartupWeather>,
    squad: Res<Squad>,
    site: Res<Blockout>,
    mut weather: ResMut<Weather>,
    mut options: ResMut<Options>,
) {
    weather.restore_mission_checkpoint(
        saved.0,
        &mut options,
        site.climate_for(squad.mission.revisiting()),
    );
    commands.remove_resource::<StartupWeather>();
}

#[allow(clippy::too_many_arguments)]
pub(super) fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    preview: Res<Preview>,
    site: Res<Blockout>,
    mut slot: ResMut<Slot>,
    mut squad: ResMut<Squad>,
    mut orbit: ResMut<Orbit>,
    mut input: ResMut<TacticalInput>,
    mut weather: ResMut<Weather>,
    mut options: ResMut<Options>,
) {
    if !window.focused || preview.screenshot.is_some() {
        return;
    }
    let menu = squad.view == super::View::Menu;
    let load = std::mem::take(&mut input.load_requested) || keys.just_pressed(KeyCode::F9);
    if menu && !load {
        return;
    }
    if !load && keys.just_pressed(KeyCode::KeyV) {
        if matches!(squad.view, super::View::Dialogue { .. }) {
            return;
        }
        if let Ok(climate) = squad.begin_revisit(&site, &mut orbit) {
            let state = weather.checkpoint(&options).for_visit(climate);
            weather.restore_mission_checkpoint(state, &mut options, Some(climate));
            *input = TacticalInput::default();
            slot.notice = None;
        }
        return;
    }
    if !load && !keys.just_pressed(KeyCode::F5) {
        return;
    }
    let Some(grid) = &preview.grid else { return };
    let result = if load {
        self::load(&slot.path, &mut squad, &mut orbit, &site, grid).map(|saved| {
            weather.restore_mission_checkpoint(
                saved,
                &mut options,
                site.climate_for(squad.mission.revisiting()),
            );
            *input = TacticalInput::default();
            if menu || matches!(squad.view, super::View::Dialogue { .. }) {
                squad.view = super::View::Field;
            }
            Notice::Loaded
        })
    } else {
        let saved = Checkpoint::capture(
            &squad,
            &orbit,
            &site,
            weather.checkpoint(&options),
            input.direct_actor(),
        );
        saved
            .store(&slot.path, &squad, &site, grid)
            .map(|_| Notice::Saved)
    };
    slot.notice = Some(result.unwrap_or_else(|error| {
        if load && missing(error.as_ref()) {
            return Notice::Missing;
        }
        warn!("M01 checkpoint {}: {error}", slot.path.display());
        if load {
            Notice::LoadFailed
        } else {
            Notice::SaveFailed
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::super::{BUNDLED_LAYOUT, BUNDLED_TERRAIN, decode, interaction::Action};
    use super::*;

    #[test]
    fn visit_shortcut_and_quickload_switch_the_scene_and_clock_together() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let start = Vec3::new(site.arrival.x, 0., -site.arrival.y);
        let start = start.with_y(player::surface(&grid, start).unwrap());
        let options = Options::default();
        let daylight = crate::daylight::Daylight {
            rotation: Quat::IDENTITY,
            color: Color::WHITE,
            source: serde_json::json!({}),
            tables: None,
        };
        let weather = Weather::new(&daylight, &options, site.climate);
        let mut squad = Squad::new([player::tests::player(), player::tests::player()]);
        for member in &mut squad.members {
            member.actor.position = start;
        }
        squad.select(2);
        squad.promote();
        squad.paused = true;
        squad.use_object(0, &grid, &site);
        let path = std::env::temp_dir().join(format!(
            "m01-visit-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut app = App::new();
        app.insert_resource(Slot {
            path: path.clone(),
            notice: None,
        })
        .insert_resource(Preview {
            scene: None,
            screenshot: None,
            focus: start,
            span: 30.,
            grid: Some(grid),
            playable: true,
            first_area: true,
        })
        .insert_resource(crate::training::player_view(start))
        .insert_resource(squad)
        .insert_resource(site)
        .insert_resource(weather)
        .insert_resource(options)
        .init_resource::<TacticalInput>()
        .add_systems(Update, shortcuts);
        app.world_mut().spawn(Window {
            focused: true,
            ..default()
        });
        let press = |app: &mut App, key| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            app.insert_resource(keys);
            app.update();
        };
        press(&mut app, KeyCode::KeyV);
        assert!(!app.world().resource::<Squad>().mission.revisiting());
        assert!(app.world().resource::<Squad>().paused);
        for action in super::super::mission::ARRIVAL_ACTIONS {
            app.world_mut()
                .resource_mut::<Squad>()
                .mission
                .use_action(action, None);
        }
        press(&mut app, KeyCode::F5);
        assert!(matches!(
            app.world().resource::<Slot>().notice,
            Some(Notice::Saved)
        ));
        press(&mut app, KeyCode::KeyV);
        let squad = app.world().resource::<Squad>();
        assert!(squad.mission.revisiting());
        assert_eq!(squad.commander, 1);
        assert_eq!(squad.mask(), 2);
        assert!(squad.members[0].in_formation);
        assert!(!squad.paused);
        assert!(
            squad
                .members
                .iter()
                .all(|member| member.interaction.is_none() && member.actor.destination.is_none())
        );
        assert_eq!(
            app.world().resource::<Weather>().sample().clock_label(),
            "08:00"
        );
        let mut orbit = app.world().resource::<Orbit>().clone();
        app.world_mut().resource_mut::<Squad>().reset(&mut orbit);
        assert!(app.world().resource::<Squad>().mission.revisiting());
        press(&mut app, KeyCode::F9);
        assert!(matches!(
            app.world().resource::<Slot>().notice,
            Some(Notice::Loaded)
        ));
        let squad = app.world().resource::<Squad>();
        assert!(!squad.mission.revisiting());
        assert!(squad.paused);
        assert_eq!(squad.members[1].interaction, Some(0));
        assert_eq!(
            app.world().resource::<Weather>().sample().clock_label(),
            "05:36"
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn checkpoint_restores_facts_and_pending_orders_transactionally() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let mut actor = player::tests::player();
        let start = Vec3::new(site.arrival.x, 0., -site.arrival.y);
        actor.position = start.with_y(player::surface(&grid, start).unwrap());
        let mut squad = Squad::new([actor]);
        let mut orbit = crate::training::player_view(start);
        let target = orbit.target;
        let options = Options::default();
        let daylight = crate::daylight::Daylight {
            rotation: Quat::IDENTITY,
            color: Color::WHITE,
            source: serde_json::json!({}),
            tables: None,
        };
        let mut weather = Weather::new(&daylight, &options, site.climate);
        weather.advance(180., &options, start);
        squad.mission.use_action(Action::Lease, site.revisit);
        squad.use_object(1, &grid, &site);
        let destination = squad.members[0].actor.destination;
        let saved = Checkpoint::capture(&squad, &orbit, &site, weather.checkpoint(&options), None);
        let encoded = serde_json::to_vec(&saved).unwrap();
        let mut decoded: Checkpoint = serde_json::from_slice(&encoded).unwrap();
        squad.reset(&mut orbit);
        decoded
            .restore(&mut squad, &mut orbit, &site, &grid)
            .unwrap();
        assert_eq!(squad.members[0].actor.destination, destination);
        assert_eq!(squad.members[0].interaction, Some(1));
        assert!(squad.mission.documents.contains(&Action::Lease));
        assert_eq!(orbit.target, target);
        let mut legacy = serde_json::to_value(&saved).unwrap();
        legacy.as_object_mut().unwrap().remove("full_map");
        let mut migrated: Checkpoint = serde_json::from_value(legacy).unwrap();
        migrated.members[0].queued.push([281., 5., -876.]);
        migrated.members[0].follow_target = Some([289., 5., -884.]);
        migrated.trail.push([285., 5., -880.]);
        migrated.align_map(true);
        migrated.align_map(true);
        assert_eq!(migrated.members[0].position[0], 1789.);
        assert_eq!(
            migrated.members[0].queued.last(),
            Some(&[1781., 5., -2376.])
        );
        assert_eq!(migrated.members[0].follow_target, Some([1789., 5., -2384.]));
        assert_eq!(migrated.trail.last(), Some(&[1785., 5., -2380.]));
        assert_eq!(migrated.camera.target[2], target.z - 1500.);
        migrated.align_map(false);
        assert_eq!(migrated.members[0].position, saved.members[0].position);
        let before = Vec3::from_array(saved.members[0].destination.unwrap());
        let after = Vec3::from_array(migrated.members[0].destination.unwrap());
        assert!(before.distance(after) < 0.00025);
        decoded.members[0].position[0] = -50.;
        assert!(
            decoded
                .restore(&mut squad, &mut orbit, &site, &grid)
                .is_err()
        );
        assert_eq!(squad.members[0].actor.destination, destination);
        assert!(squad.mission.documents.contains(&Action::Lease));
    }
}

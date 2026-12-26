//! The scene and its journal are a single atomic unit. Never fall back to a
//! Legacy checkpoint or silently start over on a failed campaign load.
use super::super::archive::Archive;
use super::super::campaign::{Session, arrival_party};
use super::super::district::District;
use super::*;
use sha2::{Digest, Sha256};
use shadow_model_viewer::campaign::{CampaignId, CampaignState, DeploymentId};

const FORMAT: &str = "zero-mandate-campaign";
const VERSION: u32 = 8;
const LIMIT: u64 = 1 << 20;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    format: String,
    version: u32,
    sha256: String,
    // Check the saved bytes before parsing, independent of float formatting.
    payload: String,
}

#[derive(Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Link {
    campaign: CampaignId,
    revision: u64,
    deployment: Option<DeploymentId>,
}

impl From<&CampaignState> for Link {
    fn from(state: &CampaignState) -> Self {
        Self {
            campaign: state.id(),
            revision: state.revision(),
            deployment: state.active().map(|d| d.id),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    link: Link,
    state: CampaignState,
    scene: Checkpoint,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    district: Option<District>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    archive: Option<Archive>,
}

impl Payload {
    fn check(self) -> SaveResult<(Session, Checkpoint)> {
        let Self {
            link,
            state,
            scene,
            district,
            archive,
        } = self;
        let archive = archive.ok_or("missing archive state")?;
        let district = district.ok_or("missing district state")?;
        if link != Link::from(&state)
            || scene.format != super::FORMAT
            || scene.version != super::VERSION
            || !scene.full_map
            || !scene.mission.is_valid()
            || scene.premises.is_none_or(|p| !p.valid(&scene.mission))
            || !district.valid(&scene.mission)
            || !archive.valid(
                &scene.mission,
                state.elapsed_minutes(),
                scene.weather.mission_minutes(),
            )
            || scene.members.len() != arrival_party().len()
            || scene.party.as_ref().is_none_or(|ids| {
                ids.len() != scene.members.len()
                    || arrival_party().iter().any(|id| !ids.contains(id))
            })
        {
            return Err("inconsistent CH01 campaign checkpoint".into());
        }
        let mut session = Session::restore(state, &scene.mission, scene.members.len())?;
        session.district = district;
        session.archive = archive;
        Ok((session, scene))
    }
}

impl Envelope {
    fn encode(data: &Payload) -> SaveResult<Self> {
        let payload = serde_json::to_string(data)?;
        Ok(Self {
            format: FORMAT.into(),
            version: VERSION,
            sha256: format!("{:x}", Sha256::digest(payload.as_bytes())),
            payload,
        })
    }

    fn read(path: &Path) -> SaveResult<(Session, Checkpoint)> {
        let mut bytes = Vec::new();
        File::open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err("campaign save exceeds the size limit".into());
        }
        let file: Self = serde_json::from_slice(&bytes)?;
        if file.format != FORMAT || !(1..=VERSION).contains(&file.version) {
            return Err("unsupported campaign save format or version".into());
        }
        if file.sha256 != format!("{:x}", Sha256::digest(file.payload.as_bytes())) {
            return Err("campaign save checksum mismatch".into());
        }
        let mut data = serde_json::from_str::<Payload>(&file.payload)?;
        if file.version == 1 {
            // Version 1 had exactly two fixed spawn slots and a numeric mask.
            let Selection::Legacy(mask @ 0..=3) = data.scene.selection else {
                return Err("invalid campaign v1 selection".into());
            };
            if data.scene.party.is_some() {
                return Err("unexpected party in campaign v1".into());
            }
            data.scene.party = Some(arrival_party().to_vec());
            data.scene.selection = Selection::Party(vec![mask & 1 != 0, mask & 2 != 0]);
        }
        if file.version < 8 {
            data.state = Session::upgrade_stock(
                data.state,
                &data.scene.mission,
                data.scene.members.len(),
                file.version,
            )?;
        }
        if file.version < 4 {
            if data.district.is_some() {
                return Err("unexpected district in older campaign".into());
            }
            data.district = Some(District::migrate(&data.scene.mission));
        }
        if file.version < 5 {
            data.district
                .as_mut()
                .ok_or("missing district state")?
                .upgrade_dialogue(&data.scene.mission)?;
        }
        if file.version < 6 {
            if data.archive.is_some() {
                return Err("unexpected archive in older campaign".into());
            }
            data.archive = Some(Archive::migrate(
                &data.scene.mission,
                data.state.elapsed_minutes(),
            ));
        }
        if file.version < 7 {
            if data.scene.premises.is_some() {
                return Err("unexpected premises in older campaign".into());
            }
            data.scene.premises = Some(Default::default());
        }
        data.check()
    }
}

pub(super) fn store(path: &Path, scene: Checkpoint, session: &Session) -> SaveResult<()> {
    let data = Payload {
        link: Link::from(&session.state),
        state: session.state.clone(),
        district: Some(session.district.clone()),
        archive: Some(session.archive.clone()),
        scene,
    };
    let file = Envelope::encode(&data)?;
    data.check()?;
    if serde_json::to_vec_pretty(&file)?.len() as u64 + 1 > LIMIT {
        return Err("campaign save exceeds the size limit".into());
    }
    match Envelope::read(path) {
        Ok(_) => {}
        Err(error) if missing(error.as_ref()) => {}
        Err(error) => return Err(format!("cannot replace the existing file: {error}").into()),
    }
    atomic_write(path, &file)
}

// The renderer can create actors in a different order on the next run.
// Translate all saved indices together before validating or mutating the world.
fn align_party(scene: &mut Checkpoint, squad: &Squad) -> SaveResult<()> {
    let saved = scene.party.as_ref().ok_or("missing party")?;
    let live: Vec<_> = squad
        .members
        .iter()
        .map(|m| m.character)
        .collect::<Option<_>>()
        .ok_or("missing character")?;
    let Selection::Party(flags) = &mut scene.selection else {
        return Err("missing party selection".into());
    };
    if saved.len() != live.len() || flags.len() != live.len() || scene.members.len() != live.len() {
        return Err("inconsistent party size".into());
    }
    let indices: std::collections::BTreeMap<_, _> = saved
        .iter()
        .copied()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let mut order: Vec<usize> = live
        .iter()
        .map(|id| indices.get(id).copied().ok_or("unknown character"))
        .collect::<Result<_, _>>()?;
    let remap = |index| {
        order
            .iter()
            .position(|i| *i == index)
            .ok_or("missing squad reference")
    };
    scene.commander = remap(scene.commander)?;
    scene.following = scene.following.map(remap).transpose()?;
    // At each new slot take the state belonging to that stable character.
    let mut actors: Vec<_> = scene.members.drain(..).map(Some).collect();
    let selected = std::mem::take(flags);
    for i in order.drain(..) {
        scene
            .members
            .push(actors[i].take().ok_or("duplicate character")?);
        flags.push(selected[i]);
    }
    scene.party = Some(live);
    Ok(())
}

pub(super) fn load(
    path: &Path,
    squad: &mut Squad,
    orbit: &mut Orbit,
    site: &Blockout,
    grid: &TerrainGrid,
) -> SaveResult<WeatherCheckpoint> {
    let (session, mut scene) = Envelope::read(path)?;
    align_party(&mut scene, squad)?;
    // The two internal playtest roles used temporary models. Translate
    // only those exact combinations, after matching the stable identity.
    for (member, live) in scene.members.iter_mut().zip(&squad.members) {
        let old = [
            (arrival_party()[0], "John", "NPC_KELLER"),
            (arrival_party()[1], "Jack", "NPC_WEBER"),
        ];
        if old.iter().any(|&(id, name, replacement)| {
            live.character == Some(id) && member.name == name && live.actor.name == replacement
        }) {
            member.name.clone_from(&live.actor.name);
        }
    }
    scene.restore(squad, orbit, site, grid)?;
    squad.campaign = Some(session);
    Ok(scene.weather)
}
#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode, mission::ARRIVAL_ACTIONS};
    use super::*;

    #[test]
    fn restore_validates_both_halves_before_changing_the_live_scene() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let start = Vec3::new(site.arrival.x, 0., -site.arrival.y);
        let start = start.with_y(player::surface(&grid, start).unwrap());
        let mut squad = Squad::new([player::tests::player(), player::tests::player()]);
        for member in &mut squad.members {
            member.actor.position = start;
        }
        squad
            .bind(Session::new(2).unwrap(), &arrival_party())
            .unwrap();
        squad.select(2);
        squad.promote();
        squad.following = Some(1);
        let original = squad.campaign.as_ref().unwrap().state.clone();
        let mut orbit = crate::training::player_view(start);
        let options = Options::default();
        let daylight = crate::daylight::Daylight {
            rotation: Quat::IDENTITY,
            color: Color::WHITE,
            source: serde_json::json!({}),
            tables: None,
        };
        let weather = Weather::new(&daylight, &options, site.climate).checkpoint(&options);
        let path = std::env::temp_dir().join(format!(
            "zm-save-{}-{}.json",
            std::process::id(),
            TEMP_NUMBER.fetch_add(1, Ordering::Relaxed)
        ));
        let snapshot = |s: &Squad, o: &Orbit| Checkpoint::capture(s, o, &site, weather, None);
        snapshot(&squad, &orbit)
            .store(&path, &squad, &site, &grid)
            .unwrap();
        assert!(Checkpoint::read(&path).is_err());
        assert!(snapshot(&squad, &orbit).write(&path).is_err());
        let bytes = fs::read(&path).unwrap();
        let decode = || {
            let file: Envelope = serde_json::from_slice(&bytes).unwrap();
            serde_json::from_str::<Payload>(&file.payload).unwrap()
        };
        squad.campaign = Some(Session::new(2).unwrap());
        squad.paused = true;
        orbit.distance += 3.;
        let distance = orbit.distance;
        let current = squad.campaign.as_ref().unwrap().state.clone();
        for i in 0..10 {
            let mut payload = decode();
            match i {
                0 => payload.link.revision += 1,
                1 => payload.scene.members[1].position[0] = -100.,
                2 => {
                    for action in ARRIVAL_ACTIONS {
                        payload.scene.mission.use_action(action, None);
                    }
                }
                3 => payload.scene.members[0].name.push('!'),
                6 => payload.scene.party.as_mut().unwrap()[1] = arrival_party()[0],
                7 => payload.scene.party.as_mut().unwrap()[1] = CharacterId::new(99).unwrap(),
                8 => payload.district = None,
                9 => {
                    payload.district.as_mut().unwrap().approach(true);
                }
                _ => {}
            }
            let mut file = Envelope::encode(&payload).unwrap();
            if i == 4 {
                file.version += 1;
            }
            if i == 5 {
                file.sha256.clear();
            }
            atomic_write(&path, &file).unwrap();
            assert!(load(&path, &mut squad, &mut orbit, &site, &grid).is_err());
            assert_eq!(squad.campaign.as_ref().unwrap().state, current);
            assert_eq!(orbit.distance, distance);
            assert!(squad.paused);
        }
        let invalid = fs::read(&path).unwrap();
        assert!(
            snapshot(&squad, &orbit)
                .store(&path, &squad, &site, &grid)
                .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), invalid);
        let mut old = decode();
        let mut journal = serde_json::to_value(&old.state).unwrap();
        for item in journal["initial_company"]["items"].as_array_mut().unwrap() {
            item.as_object_mut().unwrap().remove("wear_slot");
        }
        old.state = serde_json::from_value(journal).unwrap();
        let mut v7 = Envelope::encode(&old).unwrap();
        v7.version = 7;
        atomic_write(&path, &v7).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        old.scene.premises = None;
        let mut v6 = Envelope::encode(&old).unwrap();
        v6.version = 6;
        atomic_write(&path, &v6).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        old.archive = None;
        let mut v5 = Envelope::encode(&old).unwrap();
        v5.version = 5;
        atomic_write(&path, &v5).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        let mut v4 = Envelope::encode(&old).unwrap();
        v4.version = 4;
        atomic_write(&path, &v4).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        old.district = None;
        let mut v3 = Envelope::encode(&old).unwrap();
        v3.version = 3;
        atomic_write(&path, &v3).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        // Versions 1 and 2 predate the cabinet inventory.
        let mut journal = serde_json::to_value(&old.state).unwrap();
        journal["initial_company"]["items"] = serde_json::json!([]);
        old.state = serde_json::from_value(journal).unwrap();
        let mut v2 = Envelope::encode(&old).unwrap();
        v2.version = 2;
        atomic_write(&path, &v2).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        old.scene.party = None;
        old.scene.selection = Selection::Legacy(2);
        let mut v1 = Envelope::encode(&old).unwrap();
        v1.version = 1;
        atomic_write(&path, &v1).unwrap();
        squad.members.reverse();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.commander, 0);
        assert_eq!(squad.following, Some(0));
        assert_eq!(squad.mask(), 1);
        assert_eq!(squad.members[0].character, Some(arrival_party()[1]));
        fs::write(&path, bytes).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        assert_eq!(squad.commander, 0);
        assert_eq!(squad.following, Some(0));
        assert_eq!(squad.mask(), 1);
        assert!(!squad.paused);
        // This point on the access road was over a metre higher before
        // grading. An old checkpoint follows it, a forged height fails.
        let p = Vec3::new(1792., 0., -2380.);
        let old_y = player::surface(site.previous_ground.as_ref().unwrap(), p).unwrap();
        let new_y = player::surface(&grid, p).unwrap();
        assert!((new_y - old_y).abs() > 1.);
        let mut previous = snapshot(&squad, &orbit);
        previous.members[0].position = p.with_y(old_y + 100.).to_array();
        assert!(
            previous
                .restore(&mut squad, &mut orbit, &site, &grid)
                .is_err()
        );
        previous.members[0].position = p.with_y(old_y).to_array();
        previous
            .restore(&mut squad, &mut orbit, &site, &grid)
            .unwrap();
        assert_eq!(squad.members[0].actor.position, p.with_y(new_y));
        fs::remove_file(path).unwrap();
    }
}

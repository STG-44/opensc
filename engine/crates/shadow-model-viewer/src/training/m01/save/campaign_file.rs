//! The scene and its journal are a single atomic unit. Never fall back to a
//! Legacy checkpoint or silently start over on a failed campaign load.
use super::super::campaign::Session;
use super::*;
use sha2::{Digest, Sha256};
use shadow_model_viewer::campaign::{CampaignId, CampaignState, DeploymentId};

const FORMAT: &str = "zero-mandate-campaign";
const VERSION: u32 = 1;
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
}

impl Payload {
    fn check(self) -> SaveResult<(Session, Checkpoint)> {
        let Self { link, state, scene } = self;
        if link != Link::from(&state)
            || scene.format != super::FORMAT
            || scene.version != super::VERSION
            || !scene.full_map
            || !scene.mission.is_valid()
            || scene.members.len() != 2
        {
            return Err("inconsistent CH01 campaign checkpoint".into());
        }
        let session = Session::restore(state, &scene.mission, scene.members.len())?;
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
        if file.format != FORMAT || file.version != VERSION {
            return Err("unsupported campaign save format or version".into());
        }
        if file.sha256 != format!("{:x}", Sha256::digest(file.payload.as_bytes())) {
            return Err("campaign save checksum mismatch".into());
        }
        serde_json::from_str::<Payload>(&file.payload)?.check()
    }
}

pub(super) fn store(path: &Path, scene: Checkpoint, session: &Session) -> SaveResult<()> {
    let data = Payload {
        link: Link::from(&session.state),
        state: session.state.clone(),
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

pub(super) fn load(
    path: &Path,
    squad: &mut Squad,
    orbit: &mut Orbit,
    site: &Blockout,
    grid: &TerrainGrid,
) -> SaveResult<WeatherCheckpoint> {
    let (session, mut scene) = Envelope::read(path)?;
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
        squad.campaign = Some(Session::new(2).unwrap());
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
        for i in 0..6 {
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
        fs::write(&path, bytes).unwrap();
        load(&path, &mut squad, &mut orbit, &site, &grid).unwrap();
        assert_eq!(squad.campaign.as_ref().unwrap().state, original);
        assert!(!squad.paused);
        fs::remove_file(path).unwrap();
    }
}

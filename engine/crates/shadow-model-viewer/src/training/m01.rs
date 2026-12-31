//! First-area terrain playtest using the existing map renderer and locomotion.
use super::*;
use crate::{daylight::Daylight, map_scene::WORLD_SCALE};
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use shadow_formats::{MtfMap, TerrainConfig, TerrainGrid};
use std::{collections::HashSet, fs::File, io::Read};

mod archive;
mod audio;
mod benchmark;
mod blockout;
mod campaign;
mod dialogue;
mod display;
mod district;
mod footsteps;
mod hq;
pub(super) use hq::View;
mod interaction;
mod landscape;
mod loading;
pub(crate) use landscape::finishes::{Finishes, PendingFinishes};
pub(crate) use landscape::terrain::{TerrainSector, TerrainTint};
mod menu;
mod mission;
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
mod pacing;
mod premises;
mod roster;
mod save;
mod skylight;
mod squad;
mod tactics;
mod zoom;
pub(crate) use blockout::Blockout;
pub(crate) use squad::Squad;
pub(super) use tactics::TacticalInput;
pub(crate) use zoom::Zoom;

#[derive(Component)]
pub(super) struct ChapterBrief;

const MAGIC: &[u8] = b"OpenSC heightfield 1\n";
const HEADER_BYTES: usize = 20;
const MAX_SAMPLES: usize = 1_048_576;
const MAX_FILE_BYTES: usize = MAGIC.len() + HEADER_BYTES + MAX_SAMPLES * 4;
const WORLD_TERRAIN: &[u8] = include_bytes!("../../../../assets/m01/still-water.heightfield");
#[cfg(test)]
const BUNDLED_TERRAIN: &[u8] = include_bytes!("../../../../assets/m01/first-area.heightfield");
const BUNDLED_LAYOUT: &str = include_str!("../../../../assets/m01/blockout.json");

pub(super) fn validate_arguments(seen: &HashSet<&String>, config: &Config) -> Result<(), String> {
    let supported = [
        "--new-game",
        "--campaign",
        "--campaign-file",
        "--campaign-view",
        "--m01-terrain",
        "--m01-layout",
        "--m01-order",
        "--m01-inspect",
        "--m01-save",
        "--m01-load",
        "--m01-revisit",
        "--game-dir",
        "--overrides",
        "--window",
        "--language",
        "--scene-json",
        "--screenshot",
        "--camera-orbit",
        "--benchmark-json",
        "--weather",
        "--weather-quality",
        "--time-of-day",
        "--day-length",
        "--weather-json",
        "--weather-time",
        "--weather-flash",
        "--player-json",
        "--player-action",
        "--player-seconds",
    ];
    if let Some(argument) = seen.iter().find(|key| !supported.contains(&key.as_str())) {
        return Err(format!("{argument} is unavailable for --m01-terrain"));
    }
    if !matches!(config.player_action.as_str(), "idle" | "walk" | "run") {
        return Err("M01 locomotion diagnostics support idle, walk or run".into());
    }
    if config.new_game && (config.m01_terrain.is_some() || config.m01_layout.is_some()) {
        return Err("--new-game uses the bundled terrain and layout".into());
    }
    if config.campaign
        && (config.m01_load.is_some()
            || config.m01_save.is_some()
            || seen.iter().any(|s| s.as_str() == "--new-game"))
    {
        return Err("Use --campaign separately from the OpenSC checkpoint options".into());
    }
    if config.campaign {
        if config.scene_json.is_some() || config.environment_time.is_some() {
            return Err("Campaign saves require a gameplay or player session".into());
        }
        let slot = save::campaign_path(config);
        for output in [
            &config.player_json,
            &config.screenshot,
            &config.benchmark,
            &config.environment_json,
        ]
        .into_iter()
        .flatten()
        {
            if save::same_path(output, &slot)
                || save::same_path(output, &save::default_path())
                || save::same_path(output, &audio::settings_path())
            {
                return Err(
                    "Use separate files for campaign, checkpoints, audio and diagnostics".into(),
                );
            }
        }
        if save::same_path(&slot, &audio::settings_path()) {
            return Err("The Zero Mandate audio settings file is reserved".into());
        }
        if save::same_path(&slot, &save::default_path()) {
            return Err("The OpenSC checkpoint is reserved".into());
        }
    }
    if config.m01_revisit && config.m01_load.is_none() && !config.resume {
        return Err("--m01-revisit on requires --m01-load FILE.json or --campaign continue".into());
    }
    if (config.m01_save.is_some() || config.m01_load.is_some())
        && (config.scene_json.is_some()
            || config.environment_time.is_some()
            || config.m01_save.is_some() && config.screenshot.is_some())
    {
        return Err("M01 checkpoints require a gameplay or player diagnostic session".into());
    }
    if let Some(report) = &config.player_json
        && [config.m01_save.as_ref(), config.m01_load.as_ref()]
            .into_iter()
            .flatten()
            .any(|save| {
                save == report
                    || save
                        .canonicalize()
                        .ok()
                        .zip(report.canonicalize().ok())
                        .is_some_and(|(a, b)| a == b)
            })
    {
        return Err("Use different paths for the checkpoint and player report".into());
    }
    if config.player_seconds.is_some() && config.player_json.is_none() {
        return Err("M01 simulated movement requires --player-json".into());
    }
    if config.m01_order.is_some() && config.player_seconds.is_none() {
        return Err("--m01-order requires --player-json and --player-seconds".into());
    }
    if config.m01_inspect.is_some()
        && (config.m01_order.is_some()
            || (!config.new_game && config.m01_layout.is_none())
            || config.player_json.is_none()
            || config.player_seconds.is_none())
    {
        return Err("--m01-inspect requires a layout, --player-json and --player-seconds and excludes --m01-order".into());
    }
    Ok(())
}

fn decode(bytes: &[u8]) -> Result<(TerrainGrid, Vec2), &'static str> {
    let body = bytes
        .strip_prefix(MAGIC)
        .ok_or("unsupported terrain format")?;
    let (header, samples) = body
        .split_at_checked(HEADER_BYTES)
        .ok_or("incomplete terrain header")?;
    let word = |index: usize| {
        let at = index * 4;
        <[u8; 4]>::try_from(&header[at..at + 4]).unwrap()
    };
    let width = u32::from_le_bytes(word(0)) as usize;
    let height = u32::from_le_bytes(word(1)) as usize;
    let step = f32::from_le_bytes(word(2));
    let spawn = Vec2::new(f32::from_le_bytes(word(3)), f32::from_le_bytes(word(4)));
    if !(2..=2048).contains(&width)
        || !(2..=2048).contains(&height)
        || width * height > MAX_SAMPLES
        || !(0.25..=64.0).contains(&step)
        || samples.len() != width * height * 4
    {
        return Err("invalid terrain dimensions, spacing or sample count");
    }
    let extent = Vec2::new(width as f32 * step, height as f32 * step);
    if !spawn.is_finite() || !spawn.cmpge(Vec2::ZERO).all() || !spawn.cmple(extent).all() {
        return Err("terrain spawn is outside the map");
    }
    let heights = samples
        .as_chunks::<4>()
        .0
        .iter()
        .map(|sample| {
            let metres = f32::from_le_bytes(*sample);
            if (-10_000.0..=10_000.0).contains(&metres) {
                Ok(metres / WORLD_SCALE)
            } else {
                Err("invalid terrain elevation")
            }
        })
        .collect::<Result<_, _>>()?;
    let grid = TerrainGrid {
        config: TerrainConfig {
            name: "m01".into(),
            width,
            height,
            edge: step / WORLD_SCALE,
            height_step: 1.0,
            water_index: 0,
        },
        heights,
    };
    Ok((grid, spawn))
}

fn prepare(
    config: &Config,
) -> Result<(map_scene::MapScene, Vec2, Option<Blockout>), Box<dyn Error>> {
    let (mut grid, fallback) = if config.new_game {
        decode(WORLD_TERRAIN)?
    } else {
        let path = config.m01_terrain.as_deref().ok_or("missing M01 terrain")?;
        let mut bytes = Vec::new();
        File::open(path)?
            .take((MAX_FILE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        decode(&bytes).map_err(|error| format!("{}: {error}", path.display()))?
    };
    let site = if config.new_game {
        Some(Blockout::world(&mut grid)?)
    } else {
        config
            .m01_layout
            .as_deref()
            .map(|path| Blockout::load(path, &mut grid))
            .transpose()?
    };
    let spawn = site.as_ref().map_or(fallback, |site| site.arrival);
    let min = grid.heights.iter().copied().reduce(f32::min).unwrap();
    let max = grid.heights.iter().copied().reduce(f32::max).unwrap();
    let extent = Vec2::from_array(grid.extent()) * WORLD_SCALE;
    let initial_hour = site
        .as_ref()
        .and_then(|site| site.climate)
        .map_or(12., |climate| climate.start_hour);
    let daylight = Daylight {
        rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        color: Color::WHITE,
        source: serde_json::json!({"initial_hour": initial_hour}),
        tables: None,
    };
    let c = &grid.config;
    let mut report = serde_json::json!({
        "map": "M01",
        "terrain": {
            "extent_metres": extent.to_array(),
            "samples": [c.width, c.height],
            "spacing_metres": c.edge * WORLD_SCALE,
            "height_range_metres": [min * WORLD_SCALE, max * WORLD_SCALE],
            "triangles": if config.new_game {c.width * c.height * 2} else {(c.width + 2) * (c.height + 2) * 2},
        },
        "spawn_east_north_metres": spawn.to_array(),
        "daylight": daylight.source,
        "mission_logic": site.as_ref().is_some_and(Blockout::has_chapter),
    });
    if let Some(site) = &site {
        report["blockout"] = site.report();
    }
    let world = site.as_ref().and_then(|site| site.landscape.as_ref());
    let pixels = if let Some(world) = world {
        report["landscape"] = world.report();
        world.ground_colors(&grid)
    } else {
        // A height tint makes the imported shapes readable during terrain tests.
        grid.heights
            .iter()
            .flat_map(|height| {
                let t = (height - min) / (max - min).max(1.);
                [
                    36.0f32.lerp(129., t) as u8,
                    65.0f32.lerp(145., t) as u8,
                    70.0f32.lerp(77., t) as u8,
                    255,
                ]
            })
            .collect()
    };
    let mut texture = Image::new(
        Extent3d {
            width: c.width as u32,
            height: c.height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    texture.sampler = bevy::image::ImageSampler::linear();
    Ok((
        map_scene::MapScene {
            models: default(),
            instances: Vec::new(),
            terrain: if config.scene_json.is_some() || config.player_json.is_some() {
                Vec::new()
            } else if world.is_some() {
                landscape::terrain::tiles(
                    &grid,
                    texture.data.as_deref().expect("M01 terrain tints"),
                    false,
                )
            } else {
                vec![map_scene::terrain_mesh(&grid)]
            },
            texture,
            grid,
            daylight,
            actors: Vec::new(),
            focus: Vec3::new(
                extent.x * 0.5,
                (min + max) * 0.5 * WORLD_SCALE,
                -extent.y * 0.5,
            ),
            span: extent.max_element(),
            report,
        },
        spawn,
        site,
    ))
}

pub(super) fn run(config: &Config, catalog: Option<&AssetCatalog>) -> Result<(), Box<dyn Error>> {
    let trace_window = config.campaign
        && config.benchmark.is_none()
        && config.screenshot.is_none()
        && std::env::var("ZERO_MANDATE_TRACE_STARTUP").as_deref() == Ok("1");
    let entered = (config.benchmark.is_some() || trace_window).then(std::time::Instant::now);
    let (scene, spawn, mut site) = prepare(config)?;
    let startup = entered.map(benchmark::StartupProfile::after_prepare);
    if let Some(output) = &config.scene_json {
        std::fs::write(output, serde_json::to_string_pretty(&scene.report)? + "\n")?;
        return Ok(());
    }
    let heading = if site.is_some() {
        std::f32::consts::FRAC_PI_2
    } else {
        0.
    };
    let next_spawn = [
        Vec2::new(2.4, 1.7),
        Vec2::new(2.4, -1.7),
        Vec2::new(-2.4, 1.7),
        Vec2::new(-2.4, -1.7),
    ]
    .into_iter()
    .map(|offset| spawn + offset)
    .find(|p| {
        let point = Vec3::new(p.x, 0., -p.y);
        player::surface(&scene.grid, point).is_some_and(|height| {
            site.as_ref()
                .is_none_or(|site| site.free(point.with_y(height), 1.8))
        })
    });
    let members = if let Some(catalog) = catalog {
        let mission = training_definition(catalog)?;
        let map = MtfMap::from_bytes(&catalog.read(&format!("maps/{}", mission.map))?)?;
        let template = player::initial_actor(&mission, &map.objects)?;
        let mut members = vec![prepare_member(
            catalog,
            &scene.grid,
            template,
            spawn,
            heading,
        )?];
        if let Some(next_spawn) = next_spawn {
            let jack = map
                .objects
                .iter()
                .find(|actor| {
                    actor.class.eq_ignore_ascii_case("Bipedal")
                        && actor.name.eq_ignore_ascii_case("Jack")
                })
                .ok_or("Missing second test actor Jack in the local game installation")?;
            members.push(prepare_member(
                catalog,
                &scene.grid,
                jack,
                next_spawn,
                heading,
            )?);
        }
        members
    } else {
        use player::native::{Profile, spawn as actor};
        let ru = config.language == crate::localization::Language::Russian;
        vec![
            actor(Profile::Keller, &scene.grid, spawn, heading, ru)?,
            actor(
                Profile::Weber,
                &scene.grid,
                next_spawn.ok_or("No second CH01 arrival space")?,
                heading,
                ru,
            )?,
        ]
    };
    let mut squad = Squad::new(members);
    if config.campaign {
        squad.bind(campaign::Session::new(2)?, &campaign::arrival_party())?;
        squad.view = config.campaign_view;
    }
    let mut orbit = config.camera_orbit.clone().unwrap_or_else(|| {
        let target = squad.members[0].actor.camera_target();
        if config.new_game {
            Orbit {
                target: target - Vec3::new(11., 0., 4.),
                yaw: 2.35,
                pitch: 0.55,
                distance: 44.,
            }
        } else if site.is_some() {
            arrival_view(target)
        } else {
            player_view(target)
        }
    });
    let chapter = site.as_ref().filter(|site| site.has_chapter());
    if (config.m01_load.is_some() || config.m01_save.is_some()) && chapter.is_none() {
        return Err("M01 checkpoints require a playable chapter layout".into());
    }
    let campaign_path = config.campaign.then(|| save::campaign_path(config));
    let load_path = config
        .m01_load
        .as_ref()
        .or(campaign_path.as_ref().filter(|_| config.resume));
    let saved_weather = if let Some(path) = load_path {
        let site = chapter.ok_or("Campaign requires CH01")?;
        let weather = save::load(path, &mut squad, &mut orbit, site, &scene.grid)?;
        Some(if config.m01_revisit {
            weather.for_visit(squad.begin_revisit(site, &mut orbit)?)
        } else {
            weather
        })
    } else {
        None
    };
    if let Some(site) = &mut site {
        site.door_closed = squad.premises.door_closed;
    }
    let chapter = site.as_ref().filter(|site| site.has_chapter());
    let mut options = config.environment.clone();
    if let Some(state) = saved_weather {
        state.set_options(&mut options);
    }
    if let Some(output) = &config.player_json {
        let mut weather = if config.campaign || config.m01_save.is_some() || saved_weather.is_some()
        {
            let mut weather = crate::environment::Weather::new(
                &scene.daylight,
                &options,
                chapter.and_then(|site| site.climate_for(squad.mission.revisiting())),
            );
            if let Some(state) = saved_weather {
                weather.restore_checkpoint(state, &mut options);
            }
            Some(weather)
        } else {
            None
        };
        let mut interactions = std::collections::VecDeque::new();
        // Plain "otto" retains the historical scripted playtest path.
        let mut answer = dialogue::Reply::Accept;
        if let Some(id) = &config.m01_inspect {
            let site = site.as_ref().ok_or("M01 inspection requires a layout")?;
            for id in id.split(',') {
                let (id, choice) = match id {
                    "otto:later" if config.campaign => ("otto", dialogue::Reply::Later),
                    "otto:decline" if config.campaign => ("otto", dialogue::Reply::Decline),
                    "otto:accept" if config.campaign => ("otto", dialogue::Reply::Accept),
                    _ => (id, dialogue::Reply::Accept),
                };
                let index = site
                    .objects
                    .iter()
                    .position(|object| object.id == id)
                    .ok_or_else(|| format!("unknown M01 object: {id}"))?;
                interactions.push_back((index, choice));
            }
            if let Some((index, choice)) = interactions.pop_front() {
                answer = choice;
                squad.use_object(index, &scene.grid, site);
            }
        } else if let Some(point) = config.m01_order {
            let goal = Vec3::new(point.x, 0., -point.y);
            if player::surface(&scene.grid, goal).is_none() {
                return Err("M01 order is outside the terrain".into());
            }
            squad.order(&scene.grid, goal, config.player_action == "run", false);
        } else if !config.resume || config.player_action != "idle" {
            squad.members[0]
                .actor
                .preview_action(&config.player_action, &scene.grid);
        }
        let mut traces = squad
            .actors()
            .map(|actor| vec![actor.position.to_array()])
            .collect::<Vec<_>>();
        let footing = site
            .as_ref()
            .filter(|_| config.campaign)
            .map(landscape::Footing::new);
        let mut footsteps = Vec::new();
        for frame in 0..(config.player_seconds.unwrap_or(0.) * 60.).round() as usize {
            if squad
                .members
                .iter()
                .all(|member| member.interaction.is_none())
                && let (Some(site), Some((index, choice))) = (&site, interactions.pop_front())
            {
                answer = choice;
                squad.use_object(index, &scene.grid, site);
            }
            if let (Some(session), Some(w)) = (&mut squad.campaign, &weather) {
                session.mission_minutes = w.mission_minutes();
                session.district.sync(w);
            }
            squad.step(&scene.grid, site.as_ref(), None, 1.0 / 60.0);
            if let (Some(footing), Some(site), Some(w)) = (&footing, &site, &weather) {
                let (wetness, snow) = w.sample().ground_conditions();
                for member in &squad.members {
                    if let (Some(id), Some(contact)) = (member.character, member.stride.contact) {
                        footsteps.push(serde_json::json!({
                            "frame": frame + 1, "character": id,
                            "surface": footing.at(site, contact.position, wetness, snow),
                            "position": contact.position.to_array(),
                            "level": contact.level, "variant": contact.variant,
                        }));
                    }
                }
            }
            if matches!(squad.view, View::Dialogue { .. })
                && let Some(site) = &site
            {
                dialogue::respond(&mut squad, site, answer);
            }
            if let Some(weather) = weather.as_mut()
                && !squad.paused
            {
                weather.advance(1. / 60., &options, orbit.target);
            }
            for (trace, actor) in traces.iter_mut().zip(squad.actors()) {
                trace.push(actor.position.to_array());
            }
        }
        if let (Some(session), Some(w)) = (&mut squad.campaign, &weather) {
            session.district.sync(w);
        }
        if let (Some(path), Some(site), Some(weather)) = (
            config.m01_save.as_ref().or(config.campaign_file.as_ref()),
            chapter,
            &weather,
        ) {
            save::Checkpoint::capture(&squad, &orbit, site, weather.checkpoint(&options), None)
                .store(path, &squad, site, &scene.grid)?;
        }
        let actor = &squad.members[0].actor;
        let mut report = serde_json::json!({
            "map": "M01",
            "player": actor.report(),
            "route_failed": actor.route.failed,
            "commander": squad.commander + 1,
            "documents_read": squad.mission.documents.iter().filter_map(|action| action.document_id()).collect::<Vec<_>>(),
            "mission": site.as_ref().filter(|site| site.has_chapter()).map(|_| squad.mission.report()),
            "last_context": squad.feedback.and_then(|(index, feedback)| {
                site.as_ref().map(|site| serde_json::json!({
                    "object": site.objects[index].id, "result": feedback.text(false),
                }))
            }),
            "trace_metres": traces[0],
            "squad": squad.actors().zip(&traces).map(|(actor, trace)| serde_json::json!({
                "name": actor.display_name,
                "route_failed": actor.route.failed,
                "trace_metres": trace
            })).collect::<Vec<_>>()
        });
        if let Some(session) = &squad.campaign {
            report["footsteps"] = serde_json::Value::Array(footsteps);
            report["campaign"] = session.report(&squad.mission);
            report["campaign"]["premises"] = serde_json::json!(squad.premises);
            report["campaign"]["commander"] =
                serde_json::json!(squad.members[squad.commander].character);
            report["campaign"]["selected"] = serde_json::json!(
                squad
                    .members
                    .iter()
                    .filter(|m| m.actor.selected)
                    .map(|m| m.character)
                    .collect::<Vec<_>>()
            );
        }
        if let Some(weather) = &weather {
            report["clock"] = serde_json::json!(weather.sample().clock_label());
        }
        std::fs::write(output, serde_json::to_string_pretty(&report)? + "\n")?;
        return Ok(());
    }
    let title = if config.campaign {
        if config.language == crate::localization::Language::Russian {
            "Zero Mandate · Тихая вода"
        } else {
            "Zero Mandate · Still Water"
        }
    } else if config.language == crate::localization::Language::Russian {
        "OpenSC · M01 Тихая вода"
    } else {
        "OpenSC · M01 Still Water"
    };
    let benchmark = config.benchmark.is_some();
    let mut app = App::new();
    let mut plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: title.into(),
            resolution: config.window.into(),
            ..default()
        }),
        ..default()
    });
    if config.campaign && site.as_ref().is_some_and(Blockout::has_landscape) {
        plugins = plugins.add_after::<bevy::app::TaskPoolPlugin>(PendingFinishes::start);
    }
    app.add_plugins(plugins)
        .insert_resource(config.language)
        .add_plugins(crate::localization::LocalizationPlugin)
        .insert_resource(options)
        .add_plugins(crate::environment::EnvironmentPlugin)
        .insert_resource(Preview {
            focus: scene.focus,
            span: scene.span,
            scene: Some(scene),
            screenshot: config.screenshot.clone(),
            grid: None,
            playable: true,
            first_area: true,
        })
        .insert_resource(orbit)
        .insert_resource(squad)
        .init_resource::<TacticalInput>()
        .add_systems(
            Startup,
            (setup, squad::spawn, crate::selection::setup).chain(),
        )
        .add_systems(
            Update,
            (
                tactics::input.run_if(move || !benchmark),
                controls.run_if(move || !benchmark),
                save::shortcuts
                    .run_if(resource_exists::<save::Slot>)
                    .run_if(move || !benchmark),
                squad::tick,
                tactics::status,
                squad::visuals,
                camera.in_set(CameraUpdate),
                capture,
            )
                .chain(),
        );
    if config.campaign && (config.screenshot.is_some() || benchmark) {
        app.add_systems(Startup, snapshot_target.after(setup));
    } else if config.campaign {
        app.init_resource::<Zoom>()
            .add_systems(Update, zoom::update.after(tactics::input).before(controls));
        display::install(&mut app);
        loading::install(&mut app, config.window, config.language.0, entered);
        if let Some(origin) = entered {
            benchmark::trace_window(&mut app, origin);
        }
    }
    if config.campaign_view == View::Menu {
        app.add_systems(Startup, menu::spawn.after(setup))
            .add_systems(
                Update,
                menu::handle.after(tactics::input).before(save::shortcuts),
            )
            .add_systems(Update, menu::refresh.after(save::shortcuts));
    }
    if let Some(path) = &campaign_path {
        audio::install(&mut app, path, config.screenshot.is_some() || benchmark);
        app.add_systems(
            Startup,
            (hq::spawn, dialogue::spawn, premises::spawn, roster::spawn).after(setup),
        )
        .add_systems(
            Update,
            premises::input
                .after(save::shortcuts)
                .before(squad::tick)
                .run_if(move || !benchmark),
        )
        .add_systems(
            Update,
            (roster::refresh, squad::display_outerwear).after(squad::tick),
        )
        .add_systems(
            Update,
            (blockout::interior_view, premises::display)
                .chain()
                .after(blockout::cutaway)
                .after(CameraUpdate),
        )
        .add_systems(PostStartup, squad::prepare_outerwear)
        .add_systems(Update, crate::ui_controls::sync.before(tactics::input))
        .add_systems(
            Update,
            (hq::dossier_input, dialogue::input)
                .chain()
                .after(tactics::input)
                .before(save::shortcuts),
        )
        .add_systems(
            Update,
            (hq::refresh, hq::stock_display, dialogue::refresh).after(squad::tick),
        );
    }
    if let Some(state) = saved_weather {
        app.insert_resource(save::StartupWeather(state))
            .add_systems(Startup, save::restore_startup_weather.after(setup));
    }
    if chapter.is_some() {
        let path = campaign_path
            .or_else(|| config.m01_save.clone())
            .or_else(|| config.m01_load.clone())
            .or_else(|| {
                config
                    .m01_terrain
                    .as_ref()
                    .map(|path| path.with_extension("checkpoint.json"))
            })
            .unwrap_or_else(save::default_path);
        app.insert_resource(save::Slot {
            path,
            notice: saved_weather
                .filter(|_| !config.m01_revisit)
                .map(|_| save::Notice::Loaded),
        });
    }
    if let Some(site) = site {
        if site.has_landscape() {
            if config.campaign {
                #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
                pacing::install(&mut app);
                skylight::install(&mut app);
                blockout::daylight::install(&mut app);
            }
            crate::environment::vegetation::install(&mut app, config.campaign);
            landscape::water::install(&mut app);
            landscape::glass::install(&mut app);
            app.add_systems(Startup, landscape::grass::prepare)
                .add_systems(
                    Update,
                    (landscape::terrain::stream, landscape::grass::stream).after(CameraUpdate),
                );
            app.add_systems(
                Update,
                landscape::birds::update.after(crate::environment::WeatherPlayback),
            );
        }
        app.insert_resource(site)
            .add_systems(
                Startup,
                (blockout::spawn, landscape::spawn).chain().after(setup),
            )
            .add_systems(
                Update,
                (
                    blockout::cutaway,
                    blockout::headquarters_lights,
                    interaction::lamp_light,
                    interaction::roadside,
                    tactics::briefing,
                    landscape::woodland::detail.after(CameraUpdate),
                    display::shadow_quality.after(crate::environment::WeatherPlayback),
                    landscape::window_lights.after(crate::environment::WeatherPlayback),
                )
                    .after(squad::tick),
            );
    }
    if config.environment_json.is_some() || config.environment_time.is_some() {
        app.insert_resource(crate::environment::Probe::new(
            config.environment_json.clone(),
            config.environment_time,
            config.environment_flash,
        ));
    }
    if let (Some(file), Some(profile)) = (&config.benchmark, startup) {
        benchmark::install(&mut app, file, profile)?;
    }
    if !app.run().is_success() {
        return Err("M01 terrain playtest failed; see the game log".into());
    }
    Ok(())
}

// A hidden or occluded window can present a black swapchain on macOS.
// Render campaign diagnostics to their own target at the requested size.
#[derive(Resource)]
pub(crate) struct Snapshot(pub Handle<Image>);

fn snapshot_target(
    mut commands: Commands,
    window: Single<&Window>,
    camera: Single<Entity, With<MapCamera>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut image = Image::new_target_texture(
        window.width() as u32,
        window.height() as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= bevy::render::render_resource::TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.entity(*camera).insert((
        bevy::camera::RenderTarget::from(handle.clone()),
        bevy::camera::ShadowLodOrigin,
    ));
    commands.insert_resource(Snapshot(handle));
}

fn arrival_view(target: Vec3) -> Orbit {
    Orbit {
        target: target - Vec3::X * 8.,
        yaw: 1.7,
        pitch: 0.73,
        distance: 31.,
    }
}

fn prepare_member(
    catalog: &AssetCatalog,
    grid: &TerrainGrid,
    template: &shadow_formats::MtfObject,
    spawn: Vec2,
    heading: f32,
) -> Result<player::Player, Box<dyn Error>> {
    let actor = shadow_formats::MtfObject {
        inventory: false,
        class: template.class.clone(),
        model: template.model.clone(),
        name: template.name.clone(),
        position: Some([spawn.x / WORLD_SCALE, spawn.y / WORLD_SCALE, 0.]),
        rotation: Some([0., 0., heading]),
        id: template.id,
        properties: Vec::new(),
    };
    let mut player = player::prepare(catalog, grid, &actor)?;
    crate::stance::prepare(catalog, &mut player)?;
    Ok(player)
}

pub(super) fn prepare_order(actor: &mut player::Player, grid: &TerrainGrid, site: &Blockout) {
    if actor
        .destination
        .is_some_and(|goal| site.separated(actor.position, goal))
    {
        actor.route.clear();
        actor.route.failed = true;
        actor.destination = None;
        actor.playback.select(&actor.clips, actor.idle_clip());
        return;
    }
    let height = actor.body_height() * [1.0, 0.65, 0.25][actor.posture.index()];
    crate::navigation::prepare(
        actor,
        &crate::navigation::World::blockout(grid, site, height),
    );
}

fn grounded_camera(orbit: &mut Orbit, grid: &TerrainGrid) -> Transform {
    let [east, north] = grid.extent().map(|units| units * WORLD_SCALE);
    orbit.target.x = orbit.target.x.clamp(0., east);
    orbit.target.z = orbit.target.z.clamp(-north, 0.);
    if let Some(height) = player::surface(grid, orbit.target) {
        orbit.target.y = height + 1.4;
    }
    let mut pose = camera_pose(orbit);
    if let Some(height) = player::surface(grid, pose.translation)
        && pose.translation.y < height + 1.4
    {
        pose.translation.y = height + 1.4;
        pose.look_at(camera_focus(orbit), Vec3::Y);
    }
    pose
}

fn camera(
    squad: Res<Squad>,
    mut orbit: ResMut<Orbit>,
    preview: Res<Preview>,
    mut camera: Single<&mut Transform, With<MapCamera>>,
) {
    if let Some(grid) = &preview.grid {
        if squad.view == View::Menu {
            let first = squad.members[0].actor.camera_target();
            let second = squad.members[1].actor.camera_target();
            let mut portrait = Orbit {
                target: first.lerp(second, 0.5) - Vec3::Z * 0.4,
                yaw: -1.25,
                pitch: 0.2,
                distance: 6.4,
            };
            **camera = grounded_camera(&mut portrait, grid);
        } else {
            **camera = grounded_camera(&mut orbit, grid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_new_game_contains_the_playable_chapter() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        assert!(site.has_chapter());
        assert!(site.climate.is_some());
        let start = Vec3::new(site.arrival.x, 0., -site.arrival.y);
        let height = player::surface(&grid, start).unwrap();
        assert!(site.free(start.with_y(height), 1.8));
    }

    fn fixture() -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend(2u32.to_le_bytes());
        bytes.extend(2u32.to_le_bytes());
        for value in [4.0f32, 3., 5., 16., 20., 24., 28.] {
            bytes.extend(value.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn imported_heightfield_shares_metres_between_rays_and_movement() {
        let (grid, spawn) = decode(&fixture()).unwrap();
        assert_eq!(spawn, Vec2::new(3., 5.));
        assert_eq!(grid.extent().map(|n| n * WORLD_SCALE), [8., 8.]);
        let point = Vec3::new(2., 40., -2.);
        let hit = orders::terrain_hit(&grid, point, Vec3::NEG_Y).unwrap();
        assert!((hit.y - 22.).abs() < 1e-4);
        assert!((hit.y - player::surface(&grid, point).unwrap()).abs() < 1e-4);
    }

    #[test]
    fn rejects_truncated_or_nonfinite_terrain_and_out_of_bounds_spawn() {
        let mut bytes = fixture();
        assert!(decode(&bytes[..bytes.len() - 1]).is_err());
        let sample = MAGIC.len() + HEADER_BYTES;
        bytes[sample..sample + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(decode(&bytes).is_err());
        let mut bytes = fixture();
        let spawn_x = MAGIC.len() + 12;
        bytes[spawn_x..spawn_x + 4].copy_from_slice(&9.0f32.to_le_bytes());
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn camera_stays_inside_the_map_and_above_an_upslope() {
        let (grid, _) = decode(&fixture()).unwrap();
        let mut orbit = Orbit {
            target: Vec3::new(3., 0., 1.),
            yaw: std::f32::consts::PI,
            pitch: 0.1,
            distance: 3.,
        };
        let pose = grounded_camera(&mut orbit, &grid);
        assert_eq!(orbit.target.z, 0.);
        let height = player::surface(&grid, pose.translation).unwrap();
        assert!(pose.translation.y - height >= 1.39);
    }
}

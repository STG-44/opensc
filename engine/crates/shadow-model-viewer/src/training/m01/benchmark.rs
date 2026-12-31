//! A repeatable camera workload. Wall time between successive updates includes
//! render backpressure. It is not a GPU timer or a display refresh measurement.
use super::*;
use bevy::render::{
    Render, RenderSystems,
    render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor},
    renderer::{RenderGraph, RenderGraphSystems},
    view::ExtractedWindow,
};
use std::{collections::BTreeMap, path::Path, time::Instant};

const WARMUP: usize = 90;
const STEPS: usize = 96;
const LEGS: [&str; 4] = ["landing", "woodland", "village", "return"];
const FRAMES: usize = STEPS * LEGS.len();

// All milestones use the same monotonic origin at M01 entry. Wall time
// inside the render schedule can overlap the next main-world update.
#[derive(serde::Serialize)]
pub(super) struct StartupProfile {
    #[serde(skip)]
    entered: Instant,
    scene_prepared_ms: f64,
    app_configured_ms: f64,
    pre_startup_ms: Option<f64>,
    first_update_ms: Option<f64>,
    route_start_ms: Option<f64>,
    warmup_frame_ms: Vec<f64>,
}

impl StartupProfile {
    pub(super) fn after_prepare(entered: Instant) -> Self {
        Self {
            entered,
            scene_prepared_ms: entered.elapsed().as_secs_f64() * 1000.,
            app_configured_ms: 0.,
            pre_startup_ms: None,
            first_update_ms: None,
            route_start_ms: None,
            warmup_frame_ms: Vec::with_capacity(WARMUP),
        }
    }

    fn elapsed_ms(&self, now: Instant) -> f64 {
        now.duration_since(self.entered).as_secs_f64() * 1000.
    }
}

#[derive(Default, serde::Serialize)]
struct RenderSample {
    render_ms: f64,
    before_graph_ms: Option<f64>,
    ready_now: BTreeMap<String, usize>,
    ready: usize,
    pending: usize,
    failed: usize,
}

#[derive(Default, Resource)]
struct RenderWarmup {
    start: Option<Instant>,
    graph: Option<Instant>,
    ready: Vec<bool>,
    trace: Option<Instant>,
    acquired: bool,
    frames: usize,
    completed: Option<RenderSample>,
}

fn start_render(mut warmup: ResMut<RenderWarmup>) {
    let limit = if warmup.trace.is_some() { 12 } else { WARMUP };
    if warmup.frames < limit {
        warmup.start = Some(Instant::now());
    }
}

// Bevy processes the pipeline queue before running the root render graph.
// Observe this boundary without processing the queue a second time.
fn graph_started(mut warmup: ResMut<RenderWarmup>, windows: Query<&ExtractedWindow>) {
    if warmup.start.is_some() {
        warmup.graph = Some(Instant::now());
        warmup.acquired = windows
            .single()
            .is_ok_and(|w| w.swap_chain_texture.is_some());
    }
}

impl RenderWarmup {
    fn transition(&mut self, id: usize, ready: bool) -> bool {
        if id >= self.ready.len() {
            self.ready.resize(id + 1, false);
        }
        !std::mem::replace(&mut self.ready[id], ready) && ready
    }
}

fn finish_render(
    mut warmup: ResMut<RenderWarmup>,
    cache: Res<PipelineCache>,
    windows: Query<&ExtractedWindow>,
    cover: Option<Res<loading::Cover>>,
) {
    let Some(start) = warmup.start.take() else {
        return;
    };
    let end = Instant::now();
    let mut sample = RenderSample {
        render_ms: end.duration_since(start).as_secs_f64() * 1000.,
        before_graph_ms: warmup
            .graph
            .take()
            .map(|t| t.duration_since(start).as_secs_f64() * 1000.),
        ..default()
    };
    for (id, pipeline) in cache.pipelines().enumerate() {
        if warmup.transition(id, matches!(pipeline.state, CachedPipelineState::Ok(_))) {
            let name = match &pipeline.descriptor {
                PipelineDescriptor::RenderPipelineDescriptor(p) => &p.label,
                PipelineDescriptor::ComputePipelineDescriptor(p) => &p.label,
                PipelineDescriptor::MeshPipelineDescriptor(p) => &p.label,
            };
            *sample
                .ready_now
                .entry(name.as_deref().unwrap_or("unnamed").to_owned())
                .or_default() += 1;
        }
        match pipeline.state {
            CachedPipelineState::Ok(_) => sample.ready += 1,
            CachedPipelineState::Queued | CachedPipelineState::Creating(_) => sample.pending += 1,
            CachedPipelineState::Err(_) => sample.failed += 1,
        }
    }
    warmup.frames += 1;
    if let Some(entered) = warmup.trace {
        // A consumed surface means Bevy scheduled presentation. A monitor
        // can still be occluded and the GPU can still be rendering.
        let surface = windows.single().ok();
        let scheduled = warmup.acquired && surface.is_some_and(|w| w.swap_chain_texture.is_none());
        eprintln!(
            "M01 startup {}",
            serde_json::json!({
                "frame": warmup.frames,
                "elapsed_ms": end.duration_since(entered).as_secs_f64() * 1000.,
                "surface": surface.map(|w| [w.physical_width, w.physical_height]),
                "present_scheduled": scheduled, "loading_screen": scheduled && cover.is_some(),
                "sample": sample
            })
        );
    } else {
        warmup.completed = Some(sample);
    }
}

fn instrument_render(render: &mut SubApp, trace: Option<Instant>) {
    render
        .insert_resource(RenderWarmup { trace, ..default() })
        .add_systems(RenderGraph, graph_started.before(RenderGraphSystems::Begin))
        .add_systems(
            Render,
            (
                start_render
                    .after(RenderSystems::Prepare)
                    .before(RenderSystems::Render),
                finish_render
                    .after(RenderSystems::Render)
                    .before(RenderSystems::Cleanup),
            ),
        );
}

pub(super) fn trace_window(app: &mut App, origin: Instant) {
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        instrument_render(render, Some(origin));
    }
}

fn pose(frame: usize) -> Orbit {
    // East, north, yaw, pitch and orbit distance in metres. Each leg uses
    // the same number of frames, independent of the machine's speed.
    let stops: [[f32; 5]; 5] = [
        [1764., 2380., 2.38, 0.30, 54.],
        [1782., 2381., 2.27, 0.38, 21.],
        [1938., 2361., 1.5, 0.61, 70.],
        [2105., 2260., 0.15, 0.48, 36.],
        [1764., 2380., 2.38, 0.30, 54.],
    ];
    let leg = (frame / STEPS).min(LEGS.len() - 1);
    let t = (frame - leg * STEPS) as f32 / STEPS as f32;
    let [x, z, yaw, pitch, mut distance] =
        std::array::from_fn(|i| stops[leg][i].lerp(stops[leg + 1][i], t));
    if leg == 3 {
        distance += 130. * (t * std::f32::consts::PI).sin().powi(2);
    }
    Orbit {
        target: Vec3::new(x, 0., -z),
        yaw,
        pitch,
        distance,
    }
}

fn stats(samples: &[f64]) -> serde_json::Value {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let percentile = |p: usize| sorted[(p * sorted.len()).div_ceil(100) - 1];
    serde_json::json!({
        "fps": 1000. * samples.len() as f64 / samples.iter().sum::<f64>(),
        "p50_ms": percentile(50),
        "p95_ms": percentile(95),
        "max_ms": percentile(100)
    })
}

// Sample only the benchmark. These are wall-clock intervals on the main
// thread. Render wait includes work on the render thread and its backpressure,
// and must not be interpreted as an isolated GPU duration.
#[derive(Default, Resource)]
struct Probe {
    landscape_start: Option<Instant>,
    wait_start: Option<Instant>,
    current: Stages,
    warmup_renders: Vec<RenderSample>,
}

#[derive(Default, serde::Serialize)]
struct Stages {
    landscape_ms: Option<f64>,
    render_wait_ms: Option<f64>,
    extract_ms: Option<f64>,
    meshes_changed: usize,
    meshes_removed: usize,
}

fn begin_landscape(mut probe: ResMut<Probe>) {
    probe.landscape_start = Some(Instant::now());
}

fn end_landscape(mut probe: ResMut<Probe>) {
    probe.current.landscape_ms = probe
        .landscape_start
        .take()
        .map(|t| t.elapsed().as_secs_f64() * 1000.);
}

fn count_meshes(
    mut probe: ResMut<Probe>,
    changed: Query<(), Changed<Mesh3d>>,
    mut removed: RemovedComponents<Mesh3d>,
) {
    probe.current.meshes_changed = changed.iter().count();
    probe.current.meshes_removed = removed.read().count();
}

fn observe_extraction(app: &mut App) {
    // The outer hook waits for the preceding render and calls the inner
    // hook once the render world is available. Single-threaded renderers
    // only have the inner hook. Report unavailable spans as null.
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(sync) = app.get_sub_app_mut(bevy::render::pipelined_rendering::RenderExtractApp)
        && let Some(mut receive) = sync.take_extract()
    {
        sync.set_extract(move |main, sub| {
            main.resource_mut::<Probe>().wait_start = Some(Instant::now());
            receive(main, sub);
        });
    }
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp)
        && let Some(mut extract) = render.take_extract()
    {
        instrument_render(render, None);
        render.set_extract(move |main, sub| {
            let now = Instant::now();
            let wait = main.resource_mut::<Probe>().wait_start.take();
            // Take the preceding render's result before this extraction.
            // Keep separate timelines even when render pipelining is disabled.
            if let Some(sample) = sub.resource_mut::<RenderWarmup>().completed.take() {
                main.resource_mut::<Probe>().warmup_renders.push(sample);
            }
            extract(main, sub);
            let mut probe = main.resource_mut::<Probe>();
            probe.current.render_wait_ms =
                wait.map(|start| now.duration_since(start).as_secs_f64() * 1000.);
            probe.current.extract_ms = Some(now.elapsed().as_secs_f64() * 1000.);
        });
    }
}

#[derive(Resource)]
struct Route {
    startup: StartupProfile,
    output: File,
    frame: usize,
    start: Option<Instant>,
    samples: Vec<f64>,
    stages: Vec<Stages>,
}

fn advance(
    mut route: ResMut<Route>,
    mut probe: ResMut<Probe>,
    mut orbit: ResMut<Orbit>,
    window: Single<&Window>,
    settings: Res<crate::environment::Options>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = Instant::now();
    let frame = route.frame.saturating_sub(WARMUP);
    let completed = std::mem::take(&mut probe.current);
    if route.frame == 0 {
        route.startup.first_update_ms = Some(route.startup.elapsed_ms(now));
    }
    if route.frame == WARMUP {
        route.startup.route_start_ms = Some(route.startup.elapsed_ms(now));
    }
    if let Some(start) = route.start.replace(now) {
        let ms = now.duration_since(start).as_secs_f64() * 1000.;
        if route.frame <= WARMUP {
            route.startup.warmup_frame_ms.push(ms);
        } else {
            route.stages.push(completed);
            route.samples.push(ms);
        }
    }
    if frame == FRAMES {
        let legs = LEGS
            .iter()
            .zip(route.samples.as_chunks::<STEPS>().0.iter())
            .map(|(name, part)| (name.to_string(), stats(part)))
            .collect::<serde_json::Map<_, _>>();
        let report = serde_json::json!({
            "route": "m01-hq-village-v1", "warmup": WARMUP,
            "size": [window.width(), window.height()], "environment": settings.json(),
            "total": stats(&route.samples), "legs": legs, "frame_ms": route.samples,
            "stages": route.stages,
            "startup": route.startup, "warmup_renders": probe.warmup_renders
        });
        match serde_json::to_writer_pretty(&mut route.output, &report) {
            Ok(()) => exit.write(AppExit::Success),
            Err(error) => {
                error!("Cannot write M01 benchmark: {error}");
                exit.write(AppExit::error())
            }
        };
        return;
    }
    *orbit = pose(frame);
    route.frame += 1;
}

pub(super) fn install(
    app: &mut App,
    path: &Path,
    mut startup: StartupProfile,
) -> std::io::Result<()> {
    let output = File::create_new(path)?;
    observe_extraction(app);
    startup.app_configured_ms = startup.elapsed_ms(Instant::now());
    app.init_resource::<Probe>()
        .insert_resource(Route {
            startup,
            output,
            frame: 0,
            start: None,
            samples: Vec::with_capacity(FRAMES),
            stages: Vec::with_capacity(FRAMES),
        })
        .add_systems(
            Update,
            (
                advance.after(squad::tick).before(CameraUpdate),
                begin_landscape
                    .after(CameraUpdate)
                    .before(landscape::terrain::stream)
                    .before(landscape::grass::stream)
                    .before(landscape::woodland::detail),
                end_landscape
                    .after(landscape::terrain::stream)
                    .after(landscape::grass::stream)
                    .after(landscape::woodland::detail),
            ),
        )
        .add_systems(PreStartup, |mut route: ResMut<Route>| {
            route.startup.pre_startup_ms = Some(route.startup.elapsed_ms(Instant::now()));
        })
        .add_systems(Last, count_meshes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readiness_counts_transitions_including_recompilation() {
        let mut sample = RenderWarmup::default();
        assert!(!sample.transition(1, false));
        assert!(sample.transition(0, true));
        assert!(sample.transition(1, true));
        assert!(!sample.transition(0, true));
        assert!(!sample.transition(1, false));
        assert!(sample.transition(1, true));
        assert!(!sample.transition(0, true));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn render_observers_preserve_the_handoff_and_distinguish_a_missing_wait() {
        use bevy::{
            app::SubApp,
            render::{RenderApp, pipelined_rendering::RenderExtractApp},
        };
        let mut app = App::new();
        app.init_resource::<Probe>();
        let mut render = SubApp::new();
        render.set_extract(|main, _| main.resource_mut::<Probe>().current.meshes_changed += 1);
        let mut sync = SubApp::new();
        sync.set_extract(|main, _| main.resource_mut::<Probe>().current.meshes_removed += 1);
        app.insert_sub_app(RenderApp, render);
        app.insert_sub_app(RenderExtractApp, sync);
        observe_extraction(&mut app);
        let mut render = app.remove_sub_app(RenderApp).unwrap();
        let mut sync = app.remove_sub_app(RenderExtractApp).unwrap();
        let main = app.world_mut();
        render.world_mut().resource_mut::<RenderWarmup>().completed = Some(RenderSample {
            ready: 42,
            ..default()
        });
        render.extract(main);
        assert_eq!(main.resource::<Probe>().warmup_renders[0].ready, 42);
        let sample = &main.resource::<Probe>().current;
        assert_eq!(sample.meshes_changed, 1);
        assert!(sample.render_wait_ms.is_none());
        assert!(sample.extract_ms.is_some());
        sync.extract(main);
        render.extract(main);
        let sample = &main.resource::<Probe>().current;
        assert_eq!(sample.meshes_removed, 1);
        assert_eq!(sample.meshes_changed, 2);
        assert!(sample.render_wait_ms.is_some());
        render.extract(main);
        assert!(main.resource::<Probe>().current.render_wait_ms.is_none());
        assert_eq!(main.resource::<Probe>().warmup_renders.len(), 1);
    }

    #[test]
    fn measured_stages_align_with_the_previous_pose_and_exclude_warmup() {
        let path = std::env::temp_dir().join(format!("zm-timing-{}.json", std::process::id()));
        let mut app = App::new();
        app.insert_resource(pose(0))
            .init_resource::<crate::environment::Options>();
        app.world_mut().spawn(Window::default());
        install(
            &mut app,
            &path,
            StartupProfile::after_prepare(Instant::now()),
        )
        .unwrap();
        assert!(
            install(
                &mut App::new(),
                &path,
                StartupProfile::after_prepare(Instant::now())
            )
            .is_err()
        );
        for _ in 0..WARMUP - 1 {
            app.update();
        }
        let mesh = app.world_mut().spawn(Mesh3d::default()).id();
        app.update();
        app.update();
        assert!(app.world().resource::<Route>().stages.is_empty());
        app.world_mut().despawn(mesh);
        app.update();
        app.update();
        let route = app.world().resource::<Route>();
        let startup = &route.startup;
        assert!(startup.scene_prepared_ms <= startup.app_configured_ms);
        assert!(startup.app_configured_ms <= startup.pre_startup_ms.unwrap());
        assert!(startup.pre_startup_ms.unwrap() <= startup.first_update_ms.unwrap());
        assert_eq!(startup.warmup_frame_ms.len(), WARMUP);
        let warmup = startup.route_start_ms.unwrap() - startup.first_update_ms.unwrap();
        assert!((warmup - startup.warmup_frame_ms.iter().sum::<f64>()).abs() < 1e-6);
        assert_eq!(route.stages.len(), 2);
        assert_eq!(route.stages.len(), route.samples.len());
        assert_eq!(route.stages[0].meshes_changed, 0);
        assert_eq!(route.stages[0].meshes_removed, 0);
        assert_eq!(route.stages[1].meshes_removed, 1);
        assert!(route.stages[0].landscape_ms.is_some());
        assert!(route.stages[0].render_wait_ms.is_none());
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn route_returns_to_hq_and_stays_in_tactical_range() {
        assert_eq!(pose(0).target, pose(FRAMES).target);
        assert!((pose(FRAMES).distance - pose(0).distance).abs() < 0.001);
        for frame in 0..FRAMES {
            let a = pose(frame);
            let b = pose(frame + 1);
            assert!(a.target.distance(b.target) < 4.);
            assert!((2.5..=180.).contains(&a.distance));
            assert!((a.distance - b.distance).abs() < 5.);
        }
    }
    #[test]
    fn timings_use_elapsed_time_and_nearest_rank() {
        let sample = stats(&[10., 30., 10., 30.]);
        assert_eq!(sample["fps"], 50.);
        assert_eq!(sample["p50_ms"], 10.);
        assert_eq!(sample["p95_ms"], 30.);
    }
}

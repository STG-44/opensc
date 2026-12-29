//! A repeatable camera workload. Wall time between successive updates includes
//! render backpressure. It is not a GPU timer or a display refresh measurement.
use super::*;
use std::{path::Path, time::Instant};

const WARMUP: usize = 90;
const STEPS: usize = 96;
const LEGS: [&str; 4] = ["landing", "woodland", "village", "return"];
const FRAMES: usize = STEPS * LEGS.len();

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
        render.set_extract(move |main, sub| {
            let now = Instant::now();
            let wait = main.resource_mut::<Probe>().wait_start.take();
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
    if route.frame >= WARMUP
        && let Some(start) = route.start.replace(now)
    {
        route.stages.push(completed);
        route
            .samples
            .push(now.duration_since(start).as_secs_f64() * 1000.);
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
            "stages": route.stages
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

pub(super) fn install(app: &mut App, path: &Path) -> std::io::Result<()> {
    observe_extraction(app);
    app.init_resource::<Probe>()
        .insert_resource(Route {
            output: File::create_new(path)?,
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
        .add_systems(Last, count_meshes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        render.extract(main);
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
    }

    #[test]
    fn measured_stages_align_with_the_previous_pose_and_exclude_warmup() {
        let path = std::env::temp_dir().join(format!("zm-timing-{}.json", std::process::id()));
        let mut app = App::new();
        app.insert_resource(pose(0))
            .init_resource::<crate::environment::Options>();
        app.world_mut().spawn(Window::default());
        install(&mut app, &path).unwrap();
        assert!(install(&mut App::new(), &path).is_err());
        app.world_mut().resource_mut::<Route>().frame = WARMUP - 1;
        let mesh = app.world_mut().spawn(Mesh3d::default()).id();
        app.update();
        app.update();
        assert!(app.world().resource::<Route>().stages.is_empty());
        app.world_mut().despawn(mesh);
        app.update();
        app.update();
        let route = app.world().resource::<Route>();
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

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

#[derive(Resource)]
struct Route {
    output: File,
    frame: usize,
    start: Option<Instant>,
    samples: Vec<f64>,
}

fn advance(
    mut route: ResMut<Route>,
    mut orbit: ResMut<Orbit>,
    window: Single<&Window>,
    settings: Res<crate::environment::Options>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = Instant::now();
    let frame = route.frame.saturating_sub(WARMUP);
    if route.frame >= WARMUP
        && let Some(start) = route.start.replace(now)
    {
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
            "total": stats(&route.samples), "legs": legs, "frame_ms": route.samples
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
    app.insert_resource(Route {
        output: File::create_new(path)?,
        frame: 0,
        start: None,
        samples: Vec::with_capacity(FRAMES),
    })
    .add_systems(Update, advance.after(squad::tick).before(CameraUpdate));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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

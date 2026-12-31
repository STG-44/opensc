//! Interactive campaign startup only. Draw over the completed scene in
//! the existing swap chain, independently of the PBR and UI pipelines.
mod art;
#[cfg(target_os = "macos")]
mod mac;

use bevy::{
    input::{InputSystems, gestures::PinchGesture, mouse::MouseWheel},
    prelude::*,
    render::{
        RenderApp,
        render_resource::PipelineCache,
        renderer::{RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue},
        view::ExtractedWindow,
    },
    tasks::{AsyncComputeTaskPool, Task, block_on},
};
use opensc_localization::Locale;
use std::{
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use wgpu::util::{DeviceExt, TextureBlitter, TextureBlitterBuilder};

#[derive(Resource, Clone, Default)]
struct Loading(Arc<AtomicBool>);

#[derive(Default)]
struct Warmup {
    shown: bool,
    settled: bool,
    since: Option<Instant>,
}

impl Warmup {
    // A pipeline can only be discovered after its input textures are
    // uploaded. Allow a second quiet render before revealing the scene.
    fn reveal(&mut self, now: Instant, pending: bool) -> bool {
        let since = *self.since.get_or_insert(now);
        let ready = self.shown && self.settled && !pending;
        self.settled = !pending;
        self.shown = true;
        ready || now.duration_since(since) >= Duration::from_secs(30)
    }
}

struct Slide {
    image: wgpu::TextureView,
    blit: TextureBlitter,
    format: wgpu::TextureFormat,
}

type Artwork = Arc<OnceLock<Option<image::RgbaImage>>>;

#[derive(Resource)]
struct Pending {
    task: Task<Option<image::RgbaImage>>,
    artwork: Artwork,
    trace: Option<Instant>,
}

fn prepare(world: &mut World) {
    let Some(pending) = world.remove_resource::<Pending>() else {
        return;
    };
    let artwork = pending.artwork.get_or_init(|| block_on(pending.task));
    #[cfg(target_os = "macos")]
    if let Some(pixels) = artwork
        && let Ok(window) = world.query::<&Window>().single(world)
        && let Some(overlay) = mac::Overlay::show(&window.title, pixels)
    {
        world.insert_non_send(overlay);
        if let Some(origin) = pending.trace {
            eprintln!(
                "M01 native cover attached at {:.1} ms",
                origin.elapsed().as_secs_f64() * 1000.
            );
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (artwork, pending.trace);
}

#[derive(Resource)]
pub(super) struct Cover {
    artwork: Artwork,
    slide: Option<Slide>,
    state: Warmup,
    finished: Loading,
    trace: Option<Instant>,
}

fn blitter(device: &wgpu::Device, format: wgpu::TextureFormat) -> TextureBlitter {
    TextureBlitterBuilder::new(device, format)
        .sample_type(wgpu::FilterMode::Linear)
        .build()
}

fn paint(
    mut commands: Commands,
    mut cover: ResMut<Cover>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    pipelines: Res<PipelineCache>,
    mut window: Single<&mut ExtractedWindow>,
) {
    let (Some(target), Some(format)) = (
        &window.swap_chain_texture_view,
        window.swap_chain_texture_view_format,
    ) else {
        return;
    };
    let device = device.wgpu_device();
    if cover.slide.is_none()
        && let Some(Some(pixels)) = cover.artwork.get()
    {
        let texture = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("Still Water loading screen"),
                size: wgpu::Extent3d {
                    width: pixels.width(),
                    height: pixels.height(),
                    depth_or_array_layers: 1,
                },
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                dimension: wgpu::TextureDimension::D2,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                mip_level_count: 1,
                sample_count: 1,
                view_formats: &[],
            },
            Default::default(),
            pixels.as_raw(),
        );
        cover.slide = Some(Slide {
            image: texture.create_view(&default()),
            format,
            blit: blitter(device, format),
        });
    }
    let first = !cover.state.shown;
    if cover.slide.is_none()
        || cover.state.reveal(
            Instant::now(),
            pipelines.waiting_pipelines().next().is_some(),
        )
    {
        cover.finished.0.store(true, Ordering::Release);
        commands.remove_resource::<Cover>();
        return;
    }
    let slide = cover.slide.as_mut().unwrap();
    if slide.format != format {
        slide.blit = blitter(device, format);
        slide.format = format;
    }
    let mut encoder = device.create_command_encoder(&default());
    slide.blit.copy(device, &mut encoder, &slide.image, target);
    queue.submit([encoder.finish()]);
    // Bevy owns presentation even when the scene pipelines are pending.
    window.needs_initial_present = true;
    if first && let Some(origin) = cover.trace {
        eprintln!(
            "M01 loading artwork submitted at {:.1} ms",
            origin.elapsed().as_secs_f64() * 1000.
        );
    }
}

fn block_input(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut wheel: ResMut<Messages<MouseWheel>>,
    mut pinch: ResMut<Messages<PinchGesture>>,
) {
    keys.reset_all();
    buttons.reset_all();
    wheel.clear();
    pinch.clear();
}

fn resume(mut commands: Commands, loading: Res<Loading>, mut clock: ResMut<Time<Virtual>>) {
    if loading.0.load(Ordering::Acquire) {
        clock.unpause();
        commands.remove_resource::<Loading>();
        #[cfg(target_os = "macos")]
        commands.queue(|world: &mut World| {
            world.remove_non_send::<mac::Overlay>();
        });
    }
}

pub(super) fn install(app: &mut App, window: (u32, u32), locale: Locale, trace: Option<Instant>) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let loading = Loading::default();
    let task = AsyncComputeTaskPool::get().spawn(async move { art::compose(window, locale) });
    let artwork = Artwork::default();
    render
        .insert_resource(Cover {
            artwork: artwork.clone(),
            slide: None,
            state: default(),
            finished: loading.clone(),
            trace,
        })
        .add_systems(
            RenderGraph,
            paint
                .in_set(RenderGraphSystems::Finish)
                .run_if(resource_exists::<Cover>),
        );
    app.insert_resource(Pending {
        task,
        artwork,
        trace,
    })
    .add_systems(PreStartup, prepare);
    guard(app, loading);
}

fn guard(app: &mut App, loading: Loading) {
    app.insert_resource(loading)
        .add_systems(PreStartup, |mut clock: ResMut<Time<Virtual>>| clock.pause())
        .add_systems(
            PreUpdate,
            block_input
                .after(InputSystems)
                .run_if(resource_exists::<Loading>),
        )
        .add_systems(Last, resume.run_if(resource_exists::<Loading>));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_pipelines_restart_the_settle_check_and_a_stuck_queue_cannot_trap_the_user() {
        let mut state = Warmup::default();
        let t = Instant::now();
        for pending in [true, false, true, false] {
            assert!(!state.reveal(t, pending));
        }
        assert!(state.reveal(t, false));
        let mut state = Warmup::default();
        assert!(!state.reveal(t, true));
        assert!(state.reveal(t + Duration::from_secs(31), true));
    }
    #[test]
    fn loading_discards_input_and_returns_control_after_the_first_scene() {
        let mut app = App::new();
        app.init_resource::<Time<Virtual>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<MouseWheel>()
            .add_message::<PinchGesture>();
        let loading = Loading::default();
        guard(&mut app, loading.clone());
        let press = |world: &mut World| {
            world
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::F9);
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            world.write_message(PinchGesture(1.));
            world.write_message(MouseWheel {
                unit: bevy::input::mouse::MouseScrollUnit::Line,
                x: 0.,
                y: 1.,
                window: Entity::PLACEHOLDER,
                phase: bevy::input::touch::TouchPhase::Moved,
            });
        };
        let check = |world: &World, active| {
            assert_eq!(
                world
                    .resource::<ButtonInput<KeyCode>>()
                    .pressed(KeyCode::F9),
                active
            );
            assert_eq!(
                world
                    .resource::<ButtonInput<MouseButton>>()
                    .just_pressed(MouseButton::Left),
                active
            );
            assert_eq!(
                !world.resource::<Messages<PinchGesture>>().is_empty(),
                active
            );
            assert_eq!(!world.resource::<Messages<MouseWheel>>().is_empty(), active);
        };
        press(app.world_mut());
        app.update();
        check(app.world(), false);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        loading.0.store(true, Ordering::Release);
        app.update();
        check(app.world(), false);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        assert!(!app.world().contains_resource::<Loading>());
        press(app.world_mut());
        app.update();
        check(app.world(), true);
    }
}

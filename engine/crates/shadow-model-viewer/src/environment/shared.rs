//! Standalone campaign weather. Writing the same four small GPU uniforms in
//! place keeps material handles and mesh bindings stable as the weather changes.
use super::{ExposedSurface, Weather, surfaces, vegetation};
use bevy::{
    ecs::system::{SystemParamItem, lifetimeless::SRes},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
        render_resource::*,
        renderer::{RenderDevice, RenderQueue},
    },
    shader::ShaderRef,
};
use std::collections::HashMap;

#[derive(Resource)]
pub(super) struct Active;

struct Frame {
    elapsed: f64,
    revision: u64,
    surface: Vec3,
    gust: Vec4,
}

#[derive(Default, Resource)]
struct Buffers {
    draining: UniformBuffer<Vec4>,
    puddles: UniformBuffer<Vec4>,
    plant: UniformBuffer<Vec4>,
    gust: UniformBuffer<Vec4>,
    last: Option<(u64, f64)>,
    pending: Option<Frame>,
}

// Allocate all bindings before the first material is prepared, including
// when Bevy recreates the device. Subsequent frames keep the same handles.
fn initialize(mut commands: Commands, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let mut buffers = Buffers::default();
    for target in [
        &mut buffers.draining,
        &mut buffers.puddles,
        &mut buffers.plant,
        &mut buffers.gust,
    ] {
        target.write_buffer(&device, &queue);
    }
    commands.insert_resource(buffers);
}

fn refresh_ground(last: Option<(u64, f64)>, revision: u64, time: f64) -> bool {
    last.is_none_or(|(id, t)| id != revision || time - t >= 0.2 || time < t)
}

// Only take a snapshot while the main world is locked. Queue writes can
// block on the driver and belong in the renderer's preparation phase.
fn extract(weather: Extract<Option<Res<Weather>>>, mut buffers: ResMut<Buffers>) {
    let Some(w) = weather.as_ref() else {
        buffers.last = None;
        buffers.pending = None;
        return;
    };
    let sample = w.sample();
    buffers.pending = Some(Frame {
        elapsed: w.elapsed,
        revision: w.restore_revision(),
        surface: Vec3::new(
            sample.wetness,
            sample.snow_cover,
            sample.profile.temperature,
        ),
        gust: vegetation::gust(sample.wind(), w.elapsed),
    });
}

fn upload(mut buffers: ResMut<Buffers>, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    buffers.flush(|buffer| buffer.write_buffer(&device, &queue));
}

impl Buffers {
    fn flush(&mut self, mut submit: impl FnMut(&mut UniformBuffer<Vec4>)) {
        let Some(frame) = self.pending.take() else {
            return;
        };
        let mut write = |target: &mut UniformBuffer<Vec4>, v| {
            if *target.get() != v {
                target.set(v);
                submit(target);
            }
        };
        if refresh_ground(self.last, frame.revision, frame.elapsed) {
            write(&mut self.draining, frame.surface.extend(0.));
            write(&mut self.puddles, frame.surface.extend(1.));
            self.last = Some((frame.revision, frame.elapsed));
        }
        write(&mut self.plant, frame.surface.extend(-1.));
        write(&mut self.gust, frame.gust);
    }
}

#[derive(Asset, TypePath, Clone, Debug)]
struct Layer<const PLANT: bool> {
    puddles: bool,
}

impl<const PLANT: bool> AsBindGroup for Layer<PLANT> {
    type Data = ();
    type Param = SRes<Buffers>;

    fn label() -> &'static str {
        "M01 weather"
    }
    fn bind_group_data(&self) {}

    fn build_bind_group(
        &self,
        _: &BindGroupLayout,
        _: &RenderDevice,
        buffers: &mut SystemParamItem<'_, '_, Self::Param>,
        _: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        let mut bind = |index, value: &UniformBuffer<Vec4>| {
            let buffer = value.buffer().ok_or(AsBindGroupError::RetryNextUpdate)?;
            output.push((index, UnpreparedBindingResource::Buffer(buffer.clone())));
            Ok::<_, AsBindGroupError>(())
        };
        if PLANT {
            bind(100, &buffers.plant)?;
            bind(101, &buffers.gust)
        } else {
            bind(
                100,
                if self.puddles {
                    &buffers.puddles
                } else {
                    &buffers.draining
                },
            )
        }
    }

    fn bind_group_layout_entries(_: &RenderDevice, _: bool) -> Vec<BindGroupLayoutEntry> {
        let entry = |binding, visibility| BindGroupLayoutEntry {
            binding,
            visibility,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: BufferSize::new(16),
            },
            count: None,
        };
        let mut layout = vec![entry(100, ShaderStages::FRAGMENT)];
        if PLANT {
            layout.push(entry(101, ShaderStages::VERTEX));
        }
        layout
    }
}

impl<const PLANT: bool> MaterialExtension for Layer<PLANT> {
    fn vertex_shader() -> ShaderRef {
        if PLANT {
            vegetation::BEND.clone().into()
        } else {
            ShaderRef::Default
        }
    }
    fn prepass_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn deferred_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn fragment_shader() -> ShaderRef {
        surfaces::SURFACE_SHADER.clone().into()
    }
    fn deferred_fragment_shader() -> ShaderRef {
        Self::fragment_shader()
    }
}

type Coated<const PLANT: bool> = ExtendedMaterial<StandardMaterial, Layer<PLANT>>;
type Cache<const PLANT: bool> = HashMap<(AssetId<StandardMaterial>, bool), Handle<Coated<PLANT>>>;

type Targets<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MeshMaterial3d<StandardMaterial>,
        Has<vegetation::Plant>,
        Option<&'static ExposedSurface>,
    ),
    Or<(With<vegetation::Plant>, With<ExposedSurface>)>,
>;

fn coat<const PLANT: bool>(
    mut commands: Commands,
    targets: Targets,
    standard: Res<Assets<StandardMaterial>>,
    mut assets: ResMut<Assets<Coated<PLANT>>>,
    mut cache: Local<Cache<PLANT>>,
) {
    for (entity, source, plant, kind) in &targets {
        if plant != PLANT {
            continue;
        }
        let Some(base) = standard.get(source) else {
            continue;
        };
        if !PLANT && (base.unlit || base.perceptual_roughness <= 0.3) {
            commands.entity(entity).remove::<ExposedSurface>();
            continue;
        }
        let puddles = !PLANT && kind == Some(&ExposedSurface::Puddles);
        let material = cache.entry((source.id(), puddles)).or_insert_with(|| {
            assets.add(ExtendedMaterial {
                base: base.clone(),
                extension: Layer { puddles },
            })
        });
        commands
            .entity(entity)
            .remove::<(
                MeshMaterial3d<StandardMaterial>,
                ExposedSurface,
                vegetation::Plant,
            )>()
            .insert(MeshMaterial3d(material.clone()));
    }
}

pub(super) fn install(app: &mut App) {
    app.insert_resource(Active)
        .add_plugins((
            MaterialPlugin::<Coated<false>>::default(),
            MaterialPlugin::<Coated<true>>::default(),
        ))
        .add_systems(PostUpdate, (coat::<false>, coat::<true>));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .add_systems(RenderStartup, initialize)
            .add_systems(ExtractSchedule, extract)
            .add_systems(Render, upload.in_set(RenderSystems::PrepareResources));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_cadence_follows_the_game_clock_and_refreshes_on_reload() {
        assert!(refresh_ground(None, 0, 0.));
        let last = Some((5, 5.0));
        assert!(!refresh_ground(last, 5, 5.0));
        assert!(!refresh_ground(last, 5, 5.199));
        assert!(refresh_ground(last, 5, 5.201));
        assert!(refresh_ground(last, 6, 5.0));
        assert!(refresh_ground(last, 5, 2.));
    }

    #[test]
    fn paused_frames_skip_writes_and_restore_refreshes_both_ground_types() {
        let mut buffers = Buffers::default();
        let mut send = |elapsed, revision, wet, gust| {
            buffers.pending = Some(Frame {
                elapsed,
                revision,
                surface: Vec3::new(wet, 0.4, -3.),
                gust,
            });
            let mut writes = Vec::new();
            buffers.flush(|b| writes.push(*b.get()));
            assert!(buffers.pending.is_none());
            writes
        };
        assert_eq!(send(5., 1, 0.2, Vec4::X).len(), 4);
        assert!(send(5., 1, 0.2, Vec4::X).is_empty());
        assert_eq!(send(5.05, 1, 0.2, Vec4::Y), [Vec4::Y]);
        let wet = Vec3::new(0.9, 0.4, -3.);
        assert_eq!(send(5.1, 1, 0.9, Vec4::Y), [wet.extend(-1.)]);
        assert_eq!(send(5.1, 2, 0.9, Vec4::Y), [wet.extend(0.), wet.extend(1.)]);
    }

    fn coat_world() -> App {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Coated<false>>>()
            .init_resource::<Assets<Coated<true>>>()
            .add_systems(PostUpdate, (coat::<false>, coat::<true>));
        app
    }

    #[test]
    fn streamed_plants_reuse_the_same_material_and_leave_wind_in_the_prepass() {
        let mut app = coat_world();
        let handle = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                alpha_mode: AlphaMode::Mask(0.42),
                ..default()
            });
        let spawn = |app: &mut App| {
            app.world_mut()
                .spawn((MeshMaterial3d(handle.clone()), vegetation::Plant))
                .id()
        };
        let first = spawn(&mut app);
        app.update();
        let original = app
            .world()
            .get::<MeshMaterial3d<Coated<true>>>(first)
            .unwrap()
            .0
            .clone();
        app.world_mut().despawn(first);
        let next = spawn(&mut app);
        app.update();
        let leaf = app
            .world()
            .get::<MeshMaterial3d<Coated<true>>>(next)
            .unwrap();
        assert_eq!(original, leaf.0);
        let assets = app.world().resource::<Assets<Coated<true>>>();
        assert_eq!(assets.len(), 1);
        assert_eq!(
            assets.get(leaf).unwrap().base.alpha_mode,
            AlphaMode::Mask(0.42)
        );
        assert!(
            matches!(Layer::<true>::prepass_vertex_shader(), ShaderRef::Handle(id) if id == vegetation::BEND)
        );
        assert!(matches!(
            Layer::<false>::vertex_shader(),
            ShaderRef::Default
        ));
    }

    #[test]
    fn separate_coatings_preserve_gloss_and_ignore_unlit_surfaces() {
        let mut app = coat_world();
        let mut base = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let paint = base.add(StandardMaterial {
            perceptual_roughness: 0.82,
            ..default()
        });
        let glass = base.add(StandardMaterial {
            perceptual_roughness: 0.2,
            ..default()
        });
        let sign = base.add(StandardMaterial {
            unlit: true,
            ..default()
        });
        let wall = app
            .world_mut()
            .spawn((MeshMaterial3d(paint.clone()), ExposedSurface::Draining))
            .id();
        let street = app
            .world_mut()
            .spawn((MeshMaterial3d(paint), ExposedSurface::Puddles))
            .id();
        let bare = [glass, sign].map(|h| {
            app.world_mut()
                .spawn((MeshMaterial3d(h), ExposedSurface::Draining))
                .id()
        });
        app.update();
        let world = app.world();
        let assets = world.resource::<Assets<Coated<false>>>();
        assert_eq!(assets.len(), 2);
        for (entity, puddles) in [(wall, false), (street, true)] {
            let material = world.get::<MeshMaterial3d<Coated<false>>>(entity).unwrap();
            let coated = assets.get(material).unwrap();
            assert_eq!(coated.extension.puddles, puddles);
            assert_eq!(coated.base.perceptual_roughness, 0.82);
            assert!(
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(entity)
                    .is_none()
            );
        }
        for entity in bare {
            assert!(
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(entity)
                    .is_some()
            );
            assert!(world.get::<ExposedSurface>(entity).is_none());
        }
    }
}

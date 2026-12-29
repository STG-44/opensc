//! One wind uniform per shared vegetation material. The same deformed
//! positions feed the colour and shadow passes. Collision stays at the root.
use super::*;
use bevy::{
    asset::uuid_handle,
    pbr::{ExtendedMaterial, MaterialExtension},
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::collections::HashMap;

pub(super) const BEND: Handle<Shader> = uuid_handle!("2c950787-a6fd-41bc-965f-68fbcdb6bc96");

#[derive(Component)]
pub(crate) struct Plant;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Wind {
    #[uniform(100)]
    surface: Vec4,
    #[uniform(101)]
    gust: Vec4,
}

impl MaterialExtension for Wind {
    fn vertex_shader() -> ShaderRef {
        BEND.clone().into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        BEND.clone().into()
    }
    fn deferred_vertex_shader() -> ShaderRef {
        BEND.clone().into()
    }
    fn fragment_shader() -> ShaderRef {
        surfaces::SURFACE_SHADER.clone().into()
    }
    fn deferred_fragment_shader() -> ShaderRef {
        Self::fragment_shader()
    }
}

type Material = ExtendedMaterial<StandardMaterial, Wind>;

pub(crate) fn install(app: &mut App, campaign: bool) {
    app.world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(
            BEND.id(),
            Shader::from_wesl(
                super::shader_source("vegetation.wesl", include_str!("vegetation.wesl")),
                "opensc/environment/vegetation.wesl",
            ),
        )
        .expect("vegetation shader ID");
    if campaign {
        super::shared::install(app);
        return;
    }
    app.add_plugins(MaterialPlugin::<Material>::default())
        .add_systems(PostUpdate, update);
}

fn update(
    mut commands: Commands,
    weather: Res<Weather>,
    plants: Query<(Entity, &MeshMaterial3d<StandardMaterial>), With<Plant>>,
    base: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<Material>>,
    mut shared: Local<HashMap<AssetId<StandardMaterial>, Handle<Material>>>,
) {
    let sample = weather.sample();
    let surface = Vec4::new(
        sample.wetness,
        sample.snow_cover,
        sample.profile.temperature,
        -1.,
    );
    let gust = gust(sample.wind(), weather.elapsed);
    for (entity, handle) in &plants {
        let Some(source) = base.get(handle) else {
            continue;
        };
        let shared_material = shared.entry(handle.id()).or_insert_with(|| {
            materials.add(Material {
                base: source.clone(),
                extension: Wind { surface, gust },
            })
        });
        commands
            .entity(entity)
            .remove::<(MeshMaterial3d<StandardMaterial>, Plant)>()
            .insert(MeshMaterial3d(shared_material.clone()));
    }
    for id in shared.values() {
        if materials
            .get(id)
            .is_some_and(|m| m.extension.gust != gust || m.extension.surface != surface)
            && let Some(mut material) = materials.get_mut(id)
        {
            material.extension = Wind { surface, gust };
        }
    }
}

// All frequencies in vegetation.wesl are integer multiples of this phase.
// Wrapping in f64 keeps leaf motion smooth over long sessions and restores.
pub(super) fn gust(wind: Vec2, elapsed: f64) -> Vec4 {
    let velocity = wind.clamp_length_max(18.) / 18.;
    let phase = (elapsed * 0.2).rem_euclid(std::f64::consts::TAU) as f32;
    Vec4::new(velocity.x, velocity.y, phase, velocity.length())
}

// Match the stem displacement in vegetation.wesl for the handful of birds.
pub(crate) fn perch_offset(at: Vec3, weight: f32, weather: &Weather) -> Vec3 {
    let wave = gust(weather.sample().wind(), weather.elapsed);
    let a = (at.xz().dot(Vec2::new(0.095, 0.062)) - wave.z * 7.).sin();
    let b = (at.xz().dot(Vec2::new(-0.044, 0.154)) - wave.z * 11.).sin();
    let delta =
        wave.xy() * (weight * (0.52 + 0.34 * a + 0.22 * b)) + wave.xy().perp() * weight * b * 0.13;
    Vec3::new(delta.x, 0., delta.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wind_is_bounded_and_uses_the_weather_clock() {
        let wind = Vec2::new(30., -5.);
        let a = gust(wind, 12.);
        assert!((a.w - 1.).abs() < 1e-5 && a.xy().dot(wind) > 0.);
        assert_eq!(gust(Vec2::ZERO, 3.).w, 0.);
        assert_eq!(a, gust(wind, 12. + 5. * std::f64::consts::TAU));
        assert_ne!(a, gust(wind, 12.5));
        assert!(gust(wind * 0.1, 12.).w < a.w);
    }
}

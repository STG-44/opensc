//! Still Water uses the survey triangles for optical depth. Water height,
//! navigation and the saved terrain remain independent of the wave field.
use super::*;
use bevy::{
    asset::uuid_handle,
    pbr::{ExtendedMaterial, MaterialExtension},
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

const SHADER: Handle<Shader> = uuid_handle!("e6debc41-42fb-4642-a0d0-d86f670fa2ca");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub(in crate::training::m01) struct Lake {
    #[uniform(100)]
    sun_day: Vec4,
    #[uniform(101)]
    weather: Vec4,
    #[uniform(102)]
    waves: Vec4,
    #[texture(103)]
    #[sampler(104)]
    slopes: Handle<Image>,
    #[texture(105)]
    #[sampler(106)]
    pub(super) reflection: Option<Handle<Image>>,
    #[texture(107)]
    shingle: Handle<Image>,
    #[uniform(108)]
    bed: Vec4,
}

impl MaterialExtension for Lake {
    fn fragment_shader() -> ShaderRef {
        SHADER.clone().into()
    }
}

pub(in crate::training::m01) type Water = ExtendedMaterial<StandardMaterial, Lake>;

pub(in crate::training::m01) fn install(app: &mut App) {
    app.world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(
            SHADER.id(),
            Shader::from_wesl(
                crate::environment::shader_source("lake.wesl", include_str!("lake.wesl")),
                "opensc/environment/lake.wesl",
            ),
        )
        .expect("reservoir shader ID");
    app.add_plugins(MaterialPlugin::<Water>::default())
        .init_resource::<reflection::VisibilityFactor>()
        .add_systems(
            Update,
            reflection::prepare.after(crate::environment::WeatherPlayback),
        )
        .add_systems(PostUpdate, (reflection::follow, ripples).chain());
}

// The spectrum lives on an integer lattice, so all four edges match.
// Store its gradients once, then advect several scales in the shader.
fn wave_texture() -> Image {
    const N: usize = 256;
    let mut field = vec![Vec2::ZERO; N * N];
    for i in 0..48 {
        let theta = unit(i ^ 93) * std::f32::consts::TAU;
        let k = (Vec2::from_angle(theta) * (6. + unit(i ^ 72) * 29.)).round();
        let dir = k.normalize();
        let phase = unit(i ^ 391) * std::f32::consts::TAU;
        let spread = std::f32::consts::TAU / N as f32;
        // Reuse a single period instead of computing a sine for each texel.
        let period: [f32; N] = std::array::from_fn(|x| (phase + x as f32 * spread).cos());
        for (j, v) in field.iter_mut().enumerate() {
            let index = (j % N) as i32 * k.x as i32 + (j / N) as i32 * k.y as i32;
            *v += dir * period[index.rem_euclid(N as i32) as usize];
        }
    }
    let encode = |v: f32| (127.5 + v * 12.).round() as u8;
    finishes::pyramid(
        field
            .into_iter()
            .flat_map(|v| [encode(v.x), encode(v.y), 128, 255])
            .collect(),
        N,
        N,
        false,
    )
}

pub(in crate::training::m01) fn material(
    images: &mut Assets<Image>,
    shingle: Handle<Image>,
) -> Water {
    // Project the existing gravel continuously from the bank into the water.
    // The wet tint matches the bottom edge of shore::gravel.
    let (repeat, tint) = finishes::Finish::Track.mapping();
    debug_assert_eq!(repeat.x, repeat.y);
    let bed = (shore::wet_colour() * tint).extend(repeat.x.recip());
    Water {
        base: StandardMaterial {
            reflectance: 0.35,
            ..default()
        },
        extension: Lake {
            slopes: images.add(wave_texture()),
            shingle,
            bed,
            ..default()
        },
    }
}

fn ripples(
    weather: Res<crate::environment::Weather>,
    reflection: Res<reflection::VisibilityFactor>,
    water: Single<&MeshMaterial3d<Water>>,
    mut materials: ResMut<Assets<Water>>,
) {
    let sample = weather.sample();
    let (sun_day, conditions) = sample.reflected_sky();
    let wind = sample.wind();
    // Whole texture repeats at the wrap keep long sessions continuous.
    let phase = (weather.elapsed / 64.).rem_euclid(1.) as f32;
    let waves = Vec4::new(wind.x, wind.y, phase, reflection.0);
    if materials.get(&water.0).is_some_and(|m| {
        let e = &m.extension;
        e.waves != waves || e.sun_day != sun_day || e.weather != conditions
    }) && let Some(mut m) = materials.get_mut(&water.0)
    {
        m.extension.sun_day = sun_day;
        m.extension.weather = conditions;
        m.extension.waves = waves;
    }
}

// Keep signed depths on both sides of the bank. The terrain depth test
// hides the dry half of partially submerged triangles. Only wet cells
// have geometry, with two rows of vertex indices shared during startup.
pub(in crate::training::m01) fn sheet(grid: &TerrainGrid, level: f32) -> (Mesh, Batch) {
    let mut bank = Batch::default();
    let edge = grid.config.edge * WORLD_SCALE;
    let width = grid.config.width;
    let mut rows = [vec![None; width + 1], vec![None; width + 1]];
    let mut positions = Vec::new();
    let mut uv = Vec::new();
    let mut indices = Vec::new();
    for y in 0..grid.config.height {
        for x in 0..width {
            let corners = [(x, 0), (x + 1, 0), (x + 1, 1), (x, 1)];
            let depths = corners.map(|(col, row)| level - grid.sample(col, y + row) * WORLD_SCALE);
            if depths.iter().any(|d| *d > -shore::BAND) && depths.iter().any(|d| *d < shore::LIFT) {
                let cell = [0, 1, 2, 3].map(|i| {
                    let (col, row) = corners[i];
                    Vec3::new(
                        col as f32 * edge,
                        level - depths[i],
                        -((y + row) as f32) * edge,
                    )
                });
                shore::gravel(&mut bank, cell, level);
            }
            if depths.iter().all(|d| *d <= 0.) {
                continue;
            }
            let [a, b, c, d] = [0, 1, 2, 3].map(|i| {
                let (col, row) = corners[i];
                *rows[row][col].get_or_insert_with(|| {
                    let id = positions.len() as u32;
                    positions.push([col as f32 * edge, level, -((y + row) as f32) * edge]);
                    uv.push([depths[i], 0.]);
                    id
                })
            });
            indices.extend([a, b, c, a, c, d]);
        }
        rows.swap(0, 1);
        rows[1].fill(None);
    }
    let lake = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(indices));
    (lake, bank)
}

#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode};
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn lake_bed_reuses_the_banks_texture_scale_and_wet_colour() {
        let mut images = Assets::<Image>::default();
        let gravel = images.add(Image::default());
        let water = material(&mut images, gravel.clone());
        let lake = &water.extension;
        assert_eq!(lake.shingle, gravel);
        assert_eq!(images.len(), 2);
        let (repeat, tint) = finishes::Finish::Track.mapping();
        let p = Vec2::new(1763., -2392.);
        assert!((p * lake.bed.w - p / repeat).length() < 0.0002);
        assert_eq!(lake.bed.truncate(), shore::wet_colour() * tint);
    }

    #[test]
    fn wave_mip_chain_filters_to_a_neutral_surface() {
        let image = wave_texture();
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        let data = image.data.unwrap();
        let slopes = data[..256 * 256 * 4].as_chunks::<4>().0;
        for axis in 0..2 {
            assert!(slopes.iter().any(|v| v[axis] > 200));
            assert!(slopes.iter().any(|v| v[axis] < 55));
            assert!(data[data.len() - 4 + axis].abs_diff(128) <= 3);
        }
    }

    #[test]
    fn water_depth_matches_survey_on_both_sides_of_the_shore() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let level = site.landscape.as_ref().unwrap().water;
        let (mesh, bank) = sheet(&grid, level);
        assert!(bank.positions.len() > 1000);
        for tri in bank.positions.as_chunks::<3>().0 {
            let p = tri.map(Vec3::from_array).into_iter().sum::<Vec3>() / 3.;
            assert!(p.y < level + shore::BAND + 0.014);
            let lift = p.y - player::surface(&grid, p).unwrap();
            assert!((lift - shore::LIFT).abs() < 0.002);
        }
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let VertexAttributeValues::Float32x2(depths) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap()
        else {
            panic!("expected signed depth")
        };
        assert!(positions.len() < grid.heights.len() / 10);
        let Indices::U32(indices) = mesh.indices().unwrap() else {
            panic!("expected u32 indices")
        };
        let mut crossings = 0;
        for tri in indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from_array(positions[i as usize]));
            assert!((b - a).cross(c - a).y > 0.);
            let p = (a + b + c) / 3.;
            let values = tri.map(|i| depths[i as usize][0]);
            if values.iter().any(|v| *v > 0.) && values.iter().any(|v| *v < 0.) {
                crossings += 1;
            }
            let actual = p.y - player::surface(&grid, p).unwrap();
            assert!((actual - values.iter().sum::<f32>() / 3.).abs() < 0.002);
        }
        assert!(crossings > 100);
    }
}

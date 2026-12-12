//! A periodic ripple field on the level reservoir. Only the shading moves.
use super::*;
use bevy::{
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Component)]
pub(in crate::training::m01) struct Reservoir;

pub(in crate::training::m01) fn prepare(
    sheet: &mut Mesh,
    material: &mut StandardMaterial,
    images: &mut Assets<Image>,
    width: f32,
) {
    const N: u32 = 256;
    let mut normals = Vec::with_capacity((N * N * 4) as usize);
    let mut tint = Vec::with_capacity(normals.capacity());
    for j in 0..N {
        for i in 0..N {
            let [x, y] =
                (Vec2::new(i as f32, j as f32) * (std::f32::consts::TAU / N as f32)).to_array();
            let cross = (x * 3. - y * 5.).sin() + (x * 7. + y * 4.).cos() * 0.54;
            let a = (x * 4. + y * 21. + (x * 2. + y).sin() * 2. + cross * 1.4).sin();
            let b = (x * 9. - y * 37. + (y * 3. - x).sin() * 4. - cross).cos();
            let c = (x * 17. + y * 53. + (y * 2. + x * 5.).sin() + cross * 0.5).cos();
            let wave = (0.48 * a + 0.35 * b + 0.17 * c) * (0.77 + 0.21 * cross);
            let n = Vec3::new(0.032 * (a - b), 0.102 * wave, 1.).normalize();
            let encode = |v: f32| ((v + 1.) * 127.5).round() as u8;
            normals.extend([encode(n.x), encode(n.y), encode(n.z), 255]);
            let sheen = (wave + 0.51).max(0.).powi(4) * 0.048;
            let value = 0.92 + wave * 0.065 + sheen;
            tint.extend([
                (22. * value + sheen * 66.) as u8,
                (58. * value) as u8,
                (72. * value) as u8,
                255,
            ]);
        }
    }
    let mut texture = |data, format| {
        let mut image = Image::new(
            Extent3d {
                width: N,
                height: N,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            format,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
        images.add(image)
    };
    sheet
        .generate_tangents()
        .expect("reservoir plane has normals and UVs");
    material.uv_transform = Affine2::from_scale(Vec2::splat(width / 15.));
    material.normal_map_texture = Some(texture(normals, TextureFormat::Rgba8Unorm));
    material.base_color_texture = Some(texture(tint, TextureFormat::Rgba8UnormSrgb));
    material.base_color = Color::WHITE;
    material.perceptual_roughness = 0.29;
}

pub(in crate::training::m01) fn ripples(
    weather: Res<crate::environment::Weather>,
    water: Option<Single<&MeshMaterial3d<StandardMaterial>, With<Reservoir>>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(water) = water else { return };
    if let Some(mut material) = materials.get_mut(&water.0) {
        let t = weather.elapsed;
        material.uv_transform.translation =
            Vec2::new((t * 0.003).fract() as f32, (t * 0.011).fract() as f32);
    }
}

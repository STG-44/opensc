//! Original CH01 albedos. Unpack each swatch once so filtering and mip
//! selection cannot sample another material, including across UV repeats.
use super::*;
use bevy::{
    image::{
        CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
    },
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, ComputeTaskPool, Task, block_on},
};

const YARD: &[u8] = include_bytes!("../../../../../../assets/m01/materials/yard.png");
const CLAY: &[u8] = include_bytes!("../../../../../../assets/m01/materials/clay.png");

const WOODLAND: &[u8] = include_bytes!("../../../../../../assets/m01/materials/woodland.png");
const BARK: &[u8] = include_bytes!("../../../../../../assets/environment/textures/bark.png");
const LEAVES: &[u8] = include_bytes!("../../../../../../assets/environment/textures/leaves.png");
const SPRUCE: &[u8] = include_bytes!("../../../../../../assets/m01/materials/spruce.png");

#[derive(Resource)]
#[cfg_attr(test, derive(Default))]
pub(crate) struct Finishes {
    pub ground: Handle<StandardMaterial>,
    pub plaster: Handle<StandardMaterial>,
    pub oak: Handle<StandardMaterial>,
    pub gravel: Handle<StandardMaterial>,
    pub asphalt: Handle<StandardMaterial>,
    pub setts: Handle<StandardMaterial>,
    pub slabs: Handle<StandardMaterial>,
    pub signs: Handle<StandardMaterial>,
    pub tile: Handle<StandardMaterial>,
    pub bark: Handle<StandardMaterial>,
    pub leaves: Handle<StandardMaterial>,
    pub needles: Handle<StandardMaterial>,
    pub woodland: Handle<StandardMaterial>,
}

#[derive(Clone, Copy)]
pub(in crate::training::m01) enum Finish {
    Lime,
    Wood,
    Track,
    Roof,
}

impl Finish {
    pub(super) fn mapping(self) -> (Vec2, Vec3) {
        // Physical repeat size and linear tint compensation for vertex paint.
        match self {
            Self::Lime => (Vec2::splat(1.84), Vec3::new(1.37, 1.61, 1.97)),
            Self::Wood => (Vec2::new(2.6, 1.12), Vec3::new(2.55, 3.85, 5.6)),
            Self::Track => (Vec2::splat(2.65), Vec3::new(2.5, 2.96, 3.45)),
            Self::Roof => (Vec2::new(2.76, 2.05), Vec3::new(2.36, 6.5, 10.)),
        }
    }
}

impl Batch {
    pub(in crate::training::m01) fn textured(mut self, kind: Finish) -> Mesh {
        let (repeat, adjust) = kind.mapping();
        let mut uv = Vec::with_capacity(self.positions.len());
        let mut tangents = Vec::with_capacity(self.positions.len());
        // Joinery is built from quads. Follow each board's long edge so
        // grain runs up the posts and along horizontal rails.
        let grain = matches!(kind, Finish::Wood).then(|| {
            let (quads, remainder) = self.positions.as_chunks::<4>();
            assert!(remainder.is_empty());
            quads
                .iter()
                .map(|quad| {
                    let [a, b, c, d] = quad.map(Vec3::from_array);
                    [b - a, c - b, d - c, a - d]
                        .into_iter()
                        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
                        .unwrap()
                })
                .collect::<Vec<_>>()
        });
        for ((p, n), color) in self
            .positions
            .iter()
            .zip(&self.normals)
            .zip(&mut self.colors)
        {
            let p = Vec3::from_array(*p);
            let n = Vec3::from_array(*n);
            let axis = if let Some(edges) = &grain {
                edges[uv.len() / 4]
            } else if matches!(kind, Finish::Track) || n.y.abs() > 0.9999 {
                Vec3::X
            } else {
                Vec3::Y.cross(n)
            };
            let u = (axis - n * n.dot(axis)).normalize_or(Vec3::Z);
            let v = u.cross(n);
            let coords = if matches!(kind, Finish::Track) {
                p.xz()
            } else {
                Vec2::new(p.dot(u), p.dot(v))
            };
            uv.push((coords / repeat).to_array());
            tangents.push(u.extend(-1.).to_array());
            *color = (Vec4::from_array(*color) * adjust.extend(1.)).to_array();
        }
        self.finish()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
    }
}

fn decode(bytes: &[u8]) -> Image {
    let image = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .expect("bundled M01 material");
    if image.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb {
        image
    } else {
        image
            .convert(TextureFormat::Rgba8UnormSrgb)
            .expect("RGBA albedo")
    }
}

fn swatch(source: &Image, x: usize, y: usize, w: usize, h: usize) -> Vec<u8> {
    let width = source.width() as usize;
    let pixels = source.data.as_ref().unwrap();
    let mut region = Vec::with_capacity(w * h * 4);
    for row in y..y + h {
        let first = (row * width + x) * 4;
        region.extend_from_slice(&pixels[first..first + w * 4]);
    }
    region
}

// Include every mip down to 1x1, including for non-power-of-two sources.
// Keep RGB downsampling in approximately linear light. Normal vectors are
// stored linearly and normalized by the PBR shader after filtering.
pub(super) fn pyramid(mut data: Vec<u8>, width: usize, height: usize, srgb: bool) -> Image {
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut image = Image::new_uninit(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    let (mut w, mut h, mut start) = (width, height, 0);
    data.reserve(width * height * 2);
    while w > 1 || h > 1 {
        let next = data.len();
        for y in 0..(h / 2).max(1) {
            for x in 0..(w / 2).max(1) {
                let i = start + (2 * y * w + 2 * x) * 4;
                let right = if w > 1 { 4 } else { 0 };
                let down = if h > 1 { 4 * w } else { 0 };
                for c in i..i + 3 {
                    let [a, b, c, d] = [
                        data[c],
                        data[c + right],
                        data[c + down],
                        data[c + right + down],
                    ]
                    .map(f32::from);
                    let value = if srgb {
                        ((a * a + b * b + c * c + d * d) * 0.25).sqrt()
                    } else {
                        (a + b + c + d) * 0.25
                    };
                    data.push((value + 0.5) as u8);
                }
                let alpha = i + 3;
                let sum = u16::from(data[alpha])
                    + u16::from(data[alpha + right])
                    + u16::from(data[alpha + down])
                    + u16::from(data[alpha + right + down]);
                data.push(((sum + 2) / 4) as u8);
            }
        }
        start = next;
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        image.texture_descriptor.mip_level_count += 1;
    }
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

struct Maps {
    albedo: Image,
    normals: Option<Image>,
}

impl Maps {
    // Tileable relief at street scale. The darker joint and rounded shoulder
    // are filtered together so mortar disappears gradually in the distance.
    fn paving(slabs: bool) -> Self {
        const SIDE: usize = 384;
        let mut pixels = Vec::with_capacity(4 * SIDE * SIDE);
        let (w, h) = if slabs { (96, 96) } else { (32, 24) };
        for y in 0..SIDE {
            let row = y / h;
            for x in 0..SIDE {
                let u = (x + if slabs { 0 } else { row % 2 * w / 2 }) % SIDE;
                let seed = (row * 41 + u / w) as u32;
                let grain = unit((y * SIDE + x) as u32);
                let fleck = unit(((y / 4) * 173 + x / 4) as u32);
                let edge = |v: usize, step: usize| (v % step).min(step - 1 - v % step) as f32;
                let a = edge(u, w);
                let b = edge(y, h);
                let bevel = if slabs {
                    (a.min(b) / 2.4).min(1.)
                } else {
                    ((a.min(b).min((a + b) * 0.72 - 0.9) + fleck * 1.6 + grain - 1.2) / 3.9)
                        .clamp(0., 1.)
                };
                let stone = 167. + unit(seed) * if slabs { 27. } else { 56. };
                let tone = 83. + (stone - 83.) * bevel + (grain - 0.5) * 31. + (fleck - 0.5) * 13.;
                let warmth = (unit(seed ^ 779) - 0.5) * 17.;
                pixels.extend([
                    (tone + warmth) as u8,
                    tone as u8,
                    (tone - warmth) as u8,
                    255,
                ]);
            }
        }
        Self::new(pixels, SIDE, SIDE, if slabs { 1.15 } else { 2.2 })
    }

    fn asphalt(yard: &Image) -> Self {
        // Reuse the original aggregate at a finer scale under a cool binder.
        let mut pixels = swatch(yard, 636, 636, 608, 608);
        for p in pixels.as_chunks_mut::<4>().0 {
            let grit = (u16::from(p[0]) + u16::from(p[1]) * 2 + u16::from(p[2])) / 4;
            let tone = (97 + grit * 3 / 5) as u8;
            p.copy_from_slice(&[tone, tone, tone + 3, 255]);
        }
        Self::new(pixels, 608, 608, 1.05)
    }

    fn whole(bytes: &[u8]) -> Self {
        let image = decode(bytes);
        let (w, h) = (image.width() as usize, image.height() as usize);
        Self::new(image.data.unwrap(), w, h, 0.)
    }

    fn new(pixels: Vec<u8>, w: usize, h: usize, depth: f32) -> Self {
        // Approximate micro-relief from local contrast. Geometry supplies the
        // large profiles, overhangs and shadow-casting silhouettes.
        let normals = (depth > 0.).then(|| {
            let heights: Vec<_> = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .map(|s| (f32::from(s[0]) + 2. * f32::from(s[1]) + f32::from(s[2])) / 1020.)
                .collect();
            let mut normals = Vec::with_capacity(w * h * 4);
            for y in 0..h {
                let above = ((y + h - 1) % h) * w;
                let below = ((y + 1) % h) * w;
                for x in 0..w {
                    let dx = heights[y * w + (x + w - 1) % w] - heights[y * w + (x + 1) % w];
                    let dy = heights[above + x] - heights[below + x];
                    let n = Vec3::new(dx * depth, dy * depth, 1.).normalize();
                    let encode = |v: f32| (v * 127.5 + 128.) as u8;
                    normals.extend([encode(n.x), encode(n.y), encode(n.z), 255]);
                }
            }
            pyramid(normals, w, h, false)
        });
        Self {
            albedo: pyramid(pixels, w, h, true),
            normals,
        }
    }
}

// Start the CPU work as soon as Bevy has installed its task pools.
// Renderer and window setup can overlap it. The asset stores are only
// touched by the original startup system, in the original handle order.
#[derive(Resource)]
pub(crate) struct PendingFinishes(Option<Task<[Maps; 13]>>);

impl PendingFinishes {
    pub(in crate::training::m01) fn start(app: &mut App) {
        let task = AsyncComputeTaskPool::get().spawn(async { Self::prepare() });
        app.insert_resource(Self(Some(task)));
    }

    fn prepare() -> [Maps; 13] {
        let pool = ComputeTaskPool::get();
        let decoded = pool.scope(|scope| {
            for bytes in [YARD, CLAY] {
                scope.spawn(async move { decode(bytes) });
            }
        });
        let [yard, clay] = &decoded[..] else {
            unreachable!()
        };
        // Keep the four source regions away from the centre seam. The clay
        // swatch spans twelve pans and six complete courses between overlaps.
        let maps = pool.scope(|scope| {
            for (x, y, depth) in [(8, 8, 0.85), (636, 8, 0.95), (8, 636, 0.), (636, 636, 1.35)] {
                scope
                    .spawn(async move { Maps::new(swatch(yard, x, y, 608, 608), 608, 608, depth) });
            }
            scope.spawn(async move { Maps::new(swatch(clay, 0, 93, 1254, 1098), 1254, 1098, 1.8) });
            scope.spawn(async move { Maps::asphalt(yard) });
            scope.spawn(async { Maps::paving(false) });
            scope.spawn(async { Maps::paving(true) });
            for bytes in [BARK, LEAVES, SPRUCE, WOODLAND] {
                scope.spawn(async move { Maps::whole(bytes) });
            }
            scope.spawn(async {
                Maps {
                    albedo: storefronts::atlas(),
                    normals: None,
                }
            });
        });
        maps.try_into().unwrap_or_else(|_| unreachable!())
    }
}

impl Finishes {
    pub(crate) fn load(
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
        pending: Option<&mut PendingFinishes>,
    ) -> Self {
        let [
            lime,
            oak,
            grass,
            gravel,
            tile,
            asphalt,
            setts,
            slabs,
            bark,
            leaves,
            needles,
            woodland,
            signs,
        ] = pending
            .and_then(|pending| pending.0.take())
            .map_or_else(PendingFinishes::prepare, block_on);
        let mut add = |maps: Maps, roughness, alpha_mode| {
            materials.add(StandardMaterial {
                base_color_texture: Some(images.add(maps.albedo)),
                normal_map_texture: maps.normals.map(|map| images.add(map)),
                alpha_mode,
                double_sided: true,
                cull_mode: None,
                perceptual_roughness: roughness,
                ..default()
            })
        };
        Self {
            signs: add(signs, 0.58, AlphaMode::Opaque),
            plaster: add(lime, 0.91, AlphaMode::Opaque),
            oak: add(oak, 0.79, AlphaMode::Opaque),
            ground: add(grass, 0.96, AlphaMode::Opaque),
            gravel: add(gravel, 0.92, AlphaMode::Opaque),
            asphalt: add(asphalt, 0.87, AlphaMode::Opaque),
            setts: add(setts, 0.81, AlphaMode::Opaque),
            slabs: add(slabs, 0.88, AlphaMode::Opaque),
            tile: add(tile, 0.78, AlphaMode::Opaque),
            bark: add(bark, 0.93, AlphaMode::Opaque),
            leaves: add(leaves, 0.86, AlphaMode::Mask(0.42)),
            needles: add(needles, 0.9, AlphaMode::Mask(0.46)),
            woodland: add(woodland, 0.92, AlphaMode::Mask(0.47)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mips_keep_cutout_coverage_and_filter_albedo_in_linear_light() {
        let pixels = vec![255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mips = pyramid(pixels, 2, 2, true);
        assert_eq!(&mips.data.unwrap()[16..], &[128, 128, 128, 64]);
        let normal = pyramid(vec![128; 7 * 3 * 4], 7, 3, false);
        assert_eq!(normal.texture_descriptor.mip_level_count, 3);
        assert_eq!(normal.data.unwrap().len(), (7 * 3 + 3 + 1) * 4);
    }

    #[test]
    fn bundled_finishes_share_complete_filtered_textures() {
        ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let mut app = App::new();
        PendingFinishes::start(&mut app);
        let mut pending = app
            .world_mut()
            .remove_resource::<PendingFinishes>()
            .unwrap();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut images = Assets::<Image>::default();
        let f = Finishes::load(&mut images, &mut materials, Some(&mut pending));
        assert!(pending.0.is_none());
        assert_eq!(materials.len(), 13);
        assert_eq!(images.len(), 20);
        for handle in [
            &f.oak, &f.plaster, &f.gravel, &f.tile, &f.asphalt, &f.setts, &f.slabs,
        ] {
            let mat = materials.get(handle).unwrap();
            let base = images
                .get(mat.base_color_texture.as_ref().unwrap())
                .unwrap();
            let normals = images
                .get(mat.normal_map_texture.as_ref().unwrap())
                .unwrap();
            assert_eq!(base.size(), normals.size());
            assert_eq!(normals.texture_descriptor.format, TextureFormat::Rgba8Unorm);
            assert!(base.texture_descriptor.format.is_srgb());
        }
        for handle in [&f.leaves, &f.needles, &f.woodland] {
            let mat = materials.get(handle).unwrap();
            assert!(matches!(mat.alpha_mode, AlphaMode::Mask(_)));
            let image = images
                .get(mat.base_color_texture.as_ref().unwrap())
                .unwrap();
            let data = image.data.as_ref().unwrap();
            assert!(data.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
            assert!(data.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
        }
        for (_, image) in images.iter() {
            let (mut w, mut h) = (image.width(), image.height());
            let mut bytes = 0;
            for _ in 0..image.texture_descriptor.mip_level_count {
                bytes += w * h * 4;
                w = (w / 2).max(1);
                h = (h / 2).max(1);
            }
            assert_eq!(
                image.texture_descriptor.mip_level_count,
                1 + image.width().max(image.height()).ilog2()
            );
            assert_eq!(image.data.as_ref().unwrap().len(), bytes as usize);
        }
    }
}

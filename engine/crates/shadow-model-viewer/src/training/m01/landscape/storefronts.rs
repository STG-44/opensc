//! South-facing village frontages. The signs share one filtered atlas.
//! All lettering names a service, without copying a historical shop mark.
use super::*;
use ab_glyph::{Font, FontRef, ScaleFont, point};

const LABELS: [(&str, u32, u32); 6] = [
    ("LEBENSMITTEL", 0xf2ead1, 0x1d4258),
    ("BÄCKEREI", 0x622b22, 0xffe7ab),
    ("KIOSK", 0x22413d, 0xffefca),
    ("TANKSTELLE", 0x872e23, 0xfff1ce),
    ("DIESEL", 0x22413d, 0xffefca),
    ("BENZIN", 0x913122, 0xffedce),
];
const WIDTH: usize = 768;
const ROW: usize = 112;

pub(super) fn atlas() -> Image {
    let font = FontRef::try_from_slice(include_bytes!(
        "../../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf"
    ))
    .expect("bundled typeface");
    let font = font.as_scaled(100.);
    let mut pixels = Vec::with_capacity(WIDTH * ROW * LABELS.len() * 4);
    for (text, paper, ink) in LABELS {
        let start = pixels.len();
        let col = |t| {
            (rgb(paper).lerp(rgb(ink), t).map(f32::sqrt) * 255.)
                .as_uvec3()
                .to_array()
                .map(|v| v as u8)
        };
        let [r, g, b] = col(0.);
        pixels.extend([r, g, b, 255].repeat(WIDTH * ROW));
        let width: f32 = text.chars().map(|c| font.h_advance(font.glyph_id(c))).sum();
        let mut x = (WIDTH as f32 - width) * 0.5;
        for c in text.chars() {
            let mut glyph = font.scaled_glyph(c);
            glyph.position = point(x, 89.);
            x += font.h_advance(glyph.id);
            if let Some(shape) = font.outline_glyph(glyph) {
                let bounds = shape.px_bounds();
                shape.draw(|i, j, a| {
                    let u = bounds.min.x as usize + i as usize;
                    let v = bounds.min.y as usize + j as usize;
                    let k = start + 4 * (u + v * WIDTH);
                    pixels[k..k + 3].copy_from_slice(&col(a));
                });
            }
        }
    }
    finishes::pyramid(pixels, WIDTH, ROW * LABELS.len(), true)
}

pub(super) fn signs(
    world: &Landscape,
    trim: &mut Batch,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    finishes: &Finishes,
) {
    let mut batch = Batch::default();
    let mut uv = Vec::new();
    let mut sign = |trim: &mut Batch, centre: Vec3, row: usize, width: f32, crop: f32| {
        let h = width * ROW as f32 / (WIDTH as f32 * crop);
        trim.solid(
            centre,
            Vec3::new(width + 0.12, h + 0.10, 0.13),
            rgb(0x463d30),
        );
        let face = centre + Vec3::Z * 0.078;
        let x = Vec3::X * width * 0.5;
        let y = Vec3::Y * h * 0.5;
        batch.face(
            [face - x - y, face + x - y, face + x + y, face - x + y],
            Vec3::ONE,
        );
        for (s, t) in [(-0.5, 0.98), (0.5, 0.98), (0.5, 0.02), (-0.5, 0.02)] {
            uv.push([0.5 + s * crop, (row as f32 + t) / LABELS.len() as f32]);
        }
    };
    for b in &world.buildings {
        let front = b.base + Vec3::Z * (b.size.z * 0.5 + 0.19);
        match b.kind {
            Kind::Shop => sign(trim, front + Vec3::Y * 3.41, 0, 5.14, 1.),
            Kind::Bakery => sign(trim, front + Vec3::Y * 3.17, 1, 4.35, 0.69),
            Kind::FillingStation => {
                sign(trim, front + Vec3::Y * 2.96, 2, 1.96, 0.39);
                let [a, b, ..] = forecourt::canopy(b);
                let centre = (a + b) * 0.5;
                sign(trim, centre + Vec3::new(0., -0.41, 0.086), 3, 4.24, 0.83);
                for (side, label) in [(-1., 4), (1., 5)] {
                    let panel = centre + Vec3::new(side * 3.34, -1.66, -3.42);
                    sign(trim, panel, label, 1.68, 0.52);
                    for offset in [-0.61, 0.61] {
                        trim.solid(
                            panel + Vec3::new(offset, 0.59, 0.),
                            Vec3::new(0.042, 0.82, 0.042),
                            rgb(0x46423c),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    commands.spawn((
        Name::new("Waldbrück enamel shop signs"),
        Mesh3d(
            meshes.add(
                batch
                    .finish()
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv),
            ),
        ),
        MeshMaterial3d(finishes.signs.clone()),
        ExposedSurface::Draining,
    ));
}

pub(super) fn building(b: &Building, batch: &mut Batch, glass: &mut Batch) -> (Vec3, Vec3) {
    let (wall, trim, roof) = match b.kind {
        Kind::Bakery => (0xe8cca0, 0x683728, 0x6a5144),
        Kind::Shop => (0xe1d8b6, 0x2f4b50, 0x9e5036),
        _ => (0xe0dbcc, 0x30544e, 0x53544e),
    };
    let [wall, trim, roof] = [wall, trim, roof].map(rgb);
    let p = b.base;
    let s = b.size;
    let front = p + Vec3::Z * s.z * 0.5;
    let cream = rgb(0xf1e7ca);
    batch.solid(p + Vec3::Y * s.y * 0.5, s, wall);
    batch.solid(
        p - Vec3::Y * 0.19,
        Vec3::new(s.x + 0.19, 1.05, s.z + 0.19),
        rgb(0x736655),
    );
    let mut panel = |x: f32, y: f32, z: f32, w: f32, h: f32, color: Vec3| {
        batch.solid(front + Vec3::new(x, y, z), Vec3::new(w, h, 0.078), color);
    };
    panel(0., 1.29, 0.064, 1.65, 2.58, trim);
    panel(0., 1.35, 0.109, 1.33, 2.14, cream);
    glass.pane(
        front + Vec3::new(0., 1.58, 0.16),
        Vec3::X,
        Vec3::Z,
        1.16,
        1.47,
        true,
    );
    panel(0., 2.06, 0.18, 1.22, 0.072, trim);
    panel(0.46, 1.21, 0.21, 0.045, 0.48, rgb(0xb2945e));
    let station = b.kind == Kind::FillingStation;
    if !station {
        panel(0., 3.01, 0.065, s.x, 0.17, trim);
        panel(0., s.y - 0.13, 0.066, s.x, 0.2, trim);
        // Timber over the bakery, light boarded upper storey above the grocer (R014).
        let timber = b.kind == Kind::Bakery;
        let count = if timber { 6 } else { 58 };
        for i in 0..=count {
            let x = (s.x - 0.15) * (i as f32 / count as f32 - 0.5);
            panel(
                x,
                (s.y + 3.) * 0.5,
                0.047,
                if timber { 0.13 } else { 0.026 },
                s.y - 3.,
                if timber { trim } else { wall * 0.74 },
            );
        }
        for j in [-2., -1., 0., 1., 2.] {
            let x = j * (s.x - 0.15) / 6.;
            let w = if timber {
                1.10
            } else if j == 0. {
                0.67
            } else {
                1.42
            };
            panel(x, 4.58, 0.093, w + 0.20, 1.52, trim);
            panel(x, 4.58, 0.145, w + 0.106, 1.40, cream);
            glass.pane(
                front + Vec3::new(x, 4.58, 0.197),
                Vec3::X,
                Vec3::Z,
                w,
                1.29,
                j == 1.,
            );
            panel(x, 4.58, 0.214, 0.063, 1.30, cream);
            panel(x, 4.8, 0.215, w, 0.064, cream);
            panel(x, 3.86, 0.189, w + 0.29, 0.108, trim);
        }
    }
    let width = s.x * 0.5 - 1.56;
    for side in [-1., 1.] {
        let x = side * (width * 0.5 + 1.08);
        panel(x, 1.54, 0.07, width + 0.26, 2.12, trim);
        panel(x, 1.54, 0.119, width + 0.11, 1.98, cream);
        glass.pane(
            front + Vec3::new(x, 1.54, 0.171),
            Vec3::X,
            Vec3::Z,
            width,
            1.865,
            true,
        );
        // The room shader reserves values above one for commercial glazing.
        for v in glass.colors.iter_mut().rev().take(4) {
            v[2] = 2.;
        }
        panel(x, 2.14, 0.192, width, 0.09, trim);
        panel(x, 0.57, 0.19, width + 0.32, 0.14, trim);
        for i in 1..6 {
            let u = x + width * (i as f32 / 6. - 0.5);
            let tall = i % 2 == 0;
            panel(
                u,
                if tall { 1.54 } else { 2.31 },
                0.192,
                0.061,
                if tall { 1.88 } else { 0.33 },
                cream,
            );
        }
    }
    for side in [-1., 1.] {
        let end = p + Vec3::X * side * (s.x * 0.5 + 0.08);
        for level in 0..if station { 1 } else { 2 } {
            for z in [-1.42, 1.42] {
                let at = end + Vec3::new(0., 1.62 + level as f32 * 2.82, z);
                batch.solid(at, Vec3::new(0.11, 1.59, 1.29), trim);
                glass.pane(
                    at + Vec3::X * side * 0.073,
                    Vec3::Z,
                    Vec3::X * side,
                    1.1,
                    1.37,
                    false,
                );
                batch.solid(
                    at + Vec3::X * side * 0.093,
                    Vec3::new(0.06, 1.39, 0.066),
                    cream,
                );
            }
        }
        let stripe = front + Vec3::new(side * (s.x * 0.5 - 0.087), s.y * 0.5, 0.055);
        batch.solid(stripe, Vec3::new(0.17, s.y, 0.18), trim);
        // Display shelves behind a low rail. Cluster stock by window.
        let start = front + Vec3::new(side * (width * 0.5 + 1.08), 0.7, 0.255);
        for shelf in 0..2 {
            let ledge = start + Vec3::Y * (shelf as f32 * 0.52);
            batch.solid(ledge, Vec3::new(width, 0.07, 0.21), trim);
            for k in 0..9 {
                let mut at = ledge + Vec3::X * ((k as f32 - 4.) * width / 10.);
                let seed = k + 19 * shelf + u32::from(side > 0.) * 31;
                if unit(seed ^ 0x42) < 0.17 {
                    continue;
                }
                at.x += (unit(seed ^ 90) - 0.5) * 0.035;
                if b.kind == Kind::Bakery {
                    let bread = rgb(0xbe7739) * (0.78 + unit(seed) * 0.52);
                    batch.crown(
                        at + Vec3::Y * 0.022,
                        0.133 + unit(seed ^ 40) * 0.04,
                        0.165 + unit(seed) * 0.045,
                        bread,
                        8,
                        true,
                    );
                    for dx in [-0.046, 0.046] {
                        batch.solid(
                            at + Vec3::new(dx, 0.161, 0.092),
                            Vec3::new(0.025, 0.041, 0.053),
                            rgb(0xecc581),
                        );
                    }
                } else {
                    let paint =
                        rgb([0x9c462f, 0xc49b54, 0x426153, 0xd6caba][(seed / 3) as usize % 4]);
                    let h = 0.17 + unit(seed / 3) * 0.15;
                    batch.solid(
                        at + Vec3::Y * (0.032 + h * 0.5),
                        Vec3::new(0.135, h, 0.123),
                        paint,
                    );
                    batch.solid(
                        at + Vec3::new(0., 0.03 + h * 0.57, 0.067),
                        Vec3::new(0.109, h * 0.36, 0.014),
                        cream,
                    );
                }
            }
        }
    }
    batch.solid(
        front + Vec3::new(0., 0.13, 0.33),
        Vec3::new(1.88, 0.26, 0.72),
        rgb(0x82796a),
    );
    (wall, roof)
}

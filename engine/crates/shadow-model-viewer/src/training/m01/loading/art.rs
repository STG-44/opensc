//! Compose a single, localized image off the render thread. The launcher
//! panorama uses the right half for the cast and the left half for type.
use ab_glyph::{Font, FontRef, ScaleFont, point};
use image::{Rgba, RgbaImage, imageops};
use opensc_localization::Locale;

const ART: &[u8] = include_bytes!("../../../../../../../assets/still-water-launcher.png");
const DISPLAY: &[u8] =
    include_bytes!("../../../../../shadow-viewer/assets/fonts/RussoOne-Regular.ttf");
const SANS: &[u8] = include_bytes!("../../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf");
const IVORY: [u8; 3] = [246, 242, 222];
const GOLD: [u8; 3] = [255, 193, 100];

fn dimensions((w, h): (u32, u32)) -> (u32, u32) {
    let aspect = (w as f32 / h.max(1) as f32).clamp(0.5, 4.);
    let height = (2560. / aspect).min(1080.);
    ((height * aspect).round() as u32, height as u32)
}

fn backdrop(width: u32, height: u32) -> Option<RgbaImage> {
    let art = image::load_from_memory_with_format(ART, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let scale = (art.height() as f32 / height as f32).min(art.width() as f32 / width as f32);
    let w = (scale * width as f32).round() as u32;
    let h = (scale * height as f32).round() as u32;
    let crop = imageops::crop_imm(
        &art,
        (art.width() - w) * 4 / 5,
        (art.height() - h) / 3,
        w,
        h,
    );
    let mut photo = imageops::resize(&*crop, width, height, imageops::FilterType::Triangle);
    for (x, y, pixel) in photo.enumerate_pixels_mut() {
        let u = x as f32 / width as f32;
        let v = y as f32 / height as f32;
        let shade = (1. - u * 1.7).max(0.) * 0.78;
        let edge = ((v - 0.5).abs() * 4. - 1.).clamp(0., 1.);
        let light = (1. - shade) * (1. - 0.88 * edge * edge);
        for (c, base) in pixel.0[..3].iter_mut().zip([5., 15., 16.]) {
            *c = (base + (*c as f32 - base) * light) as u8;
        }
    }
    Some(photo)
}

struct Canvas {
    photo: RgbaImage,
    unit: f32,
}

impl Canvas {
    fn line(
        &mut self,
        font: &FontRef,
        text: &str,
        origin: (f32, f32),
        size: f32,
        tracking: f32,
        color: [u8; 3],
    ) {
        let font = font.as_scaled(size * self.unit);
        let mut x = origin.0;
        for c in text.chars() {
            let mut glyph = font.scaled_glyph(c);
            glyph.position = point(x, origin.1);
            x += font.h_advance(glyph.id) + tracking * self.unit;
            if let Some(outline) = font.outline_glyph(glyph) {
                let bounds = outline.px_bounds().min;
                outline.draw(|i, j, opacity| {
                    let u = (bounds.x as i32 + i as i32) as u32;
                    let v = (bounds.y as i32 + j as i32) as u32;
                    if let Some(pixel) = self.photo.get_pixel_mut_checked(u, v) {
                        for (c, ink) in pixel.0.iter_mut().zip(color) {
                            *c = (*c as f32 + (ink as f32 - *c as f32) * opacity) as u8;
                        }
                    }
                });
            }
        }
    }
}

pub(super) fn compose(window: (u32, u32), locale: Locale) -> Option<RgbaImage> {
    let (w, h) = dimensions(window);
    let unit = (w as f32 / 1280.).min(h as f32 / 720.);
    let mut art = Canvas {
        photo: backdrop(w, h)?,
        unit,
    };
    let display = FontRef::try_from_slice(DISPLAY).ok()?;
    let local = FontRef::try_from_slice(locale.cjk_font().unwrap_or(SANS)).ok()?;
    let left = w as f32 * 0.067;
    let mid = h as f32 * 0.5;
    art.line(
        &display,
        "ZAIKIN  INTERACTIVE",
        (left, 69. * unit),
        16.,
        3.,
        GOLD,
    );
    art.line(&display, "ZERO", (left, mid - 14. * unit), 100., 1., IVORY);
    art.line(
        &display,
        "MANDATE",
        (left, mid + 61. * unit),
        100.,
        1.,
        IVORY,
    );
    let title = format!(
        "01    /    {}",
        locale.translate("Тихая вода").to_uppercase()
    );
    art.line(
        &local,
        &title,
        (left + 4. * unit, mid + 117. * unit),
        24.,
        2.4,
        GOLD,
    );
    let baseline = h as f32 - 58. * unit;
    let height = (14. * unit).round() as u32;
    for i in 0..3 {
        for y in 0..height {
            let x = (left + i as f32 * 9. * unit) as u32 + (height - y) / 3;
            for dx in 0..(5. * unit).round() as u32 {
                art.photo.put_pixel(
                    x + dx,
                    baseline as u32 - height + y,
                    Rgba([255, 193, 100, 255]),
                );
            }
        }
    }
    art.line(
        &local,
        &locale.translate("Подготовка карты, моделей и текстур…"),
        (left + 43. * unit, baseline),
        20.,
        0.,
        IVORY,
    );
    Some(art.photo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artwork_is_bounded_and_keeps_common_aspect_ratios() {
        for size in [
            (1280, 720),
            (2560, 1440),
            (1024, 768),
            (3440, 1440),
            (720, 1280),
            (1, 0),
        ] {
            let (w, h) = dimensions(size);
            assert!((1..=2560).contains(&w) && (1..=1080).contains(&h));
            if size.1 > 0 {
                assert!((w as f32 / h as f32 - size.0 as f32 / size.1 as f32).abs() < 0.005);
            }
        }
    }

    #[test]
    fn bundled_fonts_cover_loading_text() {
        for locale in Locale::ALL {
            let font = FontRef::try_from_slice(locale.cjk_font().unwrap_or(SANS)).unwrap();
            let label = format!(
                "01    /    {} {}",
                locale.translate("Тихая вода").to_uppercase(),
                locale.translate("Подготовка карты, моделей и текстур…")
            );
            for ch in label.chars().filter(|ch| !ch.is_whitespace()) {
                assert_ne!(font.glyph_id(ch).0, 0, "{locale:?} {ch}");
            }
        }
        assert!(
            image::ImageReader::new(std::io::Cursor::new(ART))
                .with_guessed_format()
                .unwrap()
                .into_dimensions()
                .is_ok()
        );
    }
}

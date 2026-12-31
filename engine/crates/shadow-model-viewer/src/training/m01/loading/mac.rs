//! Metal can decline drawable acquisition for several frames after
//! window creation. Give the existing AppKit window its own temporary
//! image view before the first render extraction, on the main thread.
use image::{ExtendedColorType, RgbaImage, codecs::bmp::BmpEncoder};
use objc2::{AnyThread, MainThreadMarker, rc::Retained};
use objc2_app_kit::{
    NSApplication, NSAutoresizingMaskOptions as Mask, NSImage, NSImageScaling, NSImageView,
};
use objc2_foundation::NSData;

pub(super) struct Overlay(Retained<NSImageView>);

impl Overlay {
    pub(super) fn show(title: &str, pixels: &RgbaImage) -> Option<Self> {
        let main = MainThreadMarker::new()?;
        let windows = NSApplication::sharedApplication(main).windows();
        let window = (0..windows.count())
            .map(|index| windows.objectAtIndex(index))
            .find(|window| window.title().to_string() == title)?;
        let parent = window.contentView()?;
        let mut data = Vec::new();
        BmpEncoder::new(&mut data)
            .encode(
                pixels.as_raw(),
                pixels.width(),
                pixels.height(),
                ExtendedColorType::Rgba8,
            )
            .ok()?;
        let image = NSImage::initWithData(NSImage::alloc(), &NSData::from_vec(data))?;
        let view = NSImageView::imageViewWithImage(&image, main);
        view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
        view.setFrame(parent.bounds());
        view.setAutoresizingMask(Mask::ViewWidthSizable | Mask::ViewHeightSizable);
        view.setWantsLayer(true);
        parent.addSubview(&view);
        window.displayIfNeeded();
        Some(Self(view))
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.0.removeFromSuperview();
    }
}

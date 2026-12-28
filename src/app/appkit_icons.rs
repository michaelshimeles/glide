//! AppKit images backed by the embedded Chunk interface-icon masks.

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::{NSBitmapFormat, NSBitmapImageRep, NSCalibratedRGBColorSpace, NSImage};
use objc2_core_foundation::{CGFloat, CGSize};

use super::icons::Icon;
use crate::util::ns;

/// Decode an embedded Chunk PNG into a template image for AppKit controls.
pub fn image(icon: Icon, description: &str, size: CGFloat) -> Option<Retained<NSImage>> {
    let rgba = image::load_from_memory(icon.png()).ok()?.to_rgba8();
    let width = isize::try_from(rgba.width()).ok()?;
    let height = isize::try_from(rgba.height()).ok()?;
    let row_bytes = usize::try_from(rgba.width()).ok()?.checked_mul(4)?;
    let bytes_per_row = isize::try_from(row_bytes).ok()?;

    // SAFETY: a null planes pointer asks AppKit to allocate the pixel storage.
    // The dimensions and formats describe the 8-bit, non-planar RGBA buffer
    // copied into that allocation below.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            width,
            height,
            8,
            4,
            true,
            false,
            NSCalibratedRGBColorSpace,
            NSBitmapFormat::AlphaNonpremultiplied,
            bytes_per_row,
            32,
        )
    }?;
    let pixels = rep.bitmapData();
    if pixels.is_null() || rep.bytesPerRow() != bytes_per_row {
        return None;
    }
    // SAFETY: AppKit allocated `row_bytes * height` bytes for this representation;
    // the decoded RGBA buffer contains exactly that many bytes and cannot overlap it.
    unsafe {
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), pixels, rgba.len());
    }

    let image = NSImage::initWithSize(NSImage::alloc(), CGSize::new(size, size));
    image.addRepresentation(&rep);
    image.setTemplate(true);
    image.setAccessibilityDescription(Some(&ns(description)));
    Some(image)
}

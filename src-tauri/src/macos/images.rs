//! Small PNG versions of images and icons, for the interface.

use objc2::AnyThread;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage};
use objc2_core_foundation::{CFData, CFDictionary, CFRetained, CFString, CFURL};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_image_io::{
    CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform,
    kCGImageSourceThumbnailMaxPixelSize,
};
use std::ffi::c_void;
use std::path::Path;

fn source(data: &[u8]) -> Option<CFRetained<CGImageSource>> {
    unsafe { CGImageSource::with_data(&CFData::from_bytes(data), None) }
}

pub fn is_image(data: &[u8]) -> bool {
    source(data).is_some_and(|source| unsafe { source.count() } > 0)
}

/// Fits the image in a square of `size` pixels. The file is read in parts, not copied to memory.
pub fn thumbnail(file: &Path, size: i32) -> Option<Vec<u8>> {
    let small = autoreleasepool(|_| shrink(file, size));
    free_unused_memory();
    small
}

/// After a large image, the system keeps its space for the app; this gives it back.
pub fn free_unused_memory() {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut c_void, goal: usize) -> usize;
    }
    unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
}

fn shrink(file: &Path, size: i32) -> Option<Vec<u8>> {
    let source = unsafe { CGImageSource::with_url(&*CFURL::from_file_path(file)?, None) }?;
    let key = |name: &CFString| NSString::from_str(&name.to_string());
    let (always, transform, limit) = unsafe {
        (
            key(kCGImageSourceCreateThumbnailFromImageAlways),
            key(kCGImageSourceCreateThumbnailWithTransform),
            key(kCGImageSourceThumbnailMaxPixelSize),
        )
    };
    let options: Retained<NSDictionary<NSString, NSNumber>> = NSDictionary::from_slices(
        &[&*always, &*transform, &*limit],
        &[&*NSNumber::new_bool(true), &*NSNumber::new_bool(true), &*NSNumber::new_i32(size)],
    );
    // `NSDictionary` and `CFDictionary` are the same object.
    let options = unsafe { &*Retained::as_ptr(&options).cast::<CFDictionary>() };
    png(&*unsafe { source.thumbnail_at_index(0, Some(options)) }?)
}

/// Must run on the main thread.
pub fn icon(image: &NSImage, size: f64) -> Option<Vec<u8>> {
    let mut frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size, size));
    png(&*unsafe { image.CGImageForProposedRect_context_hints(&mut frame, None, None) }?)
}

fn png(image: &CGImage) -> Option<Vec<u8>> {
    let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), image);
    let options: Retained<NSDictionary<NSString, AnyObject>> = NSDictionary::new();
    let data = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &options) }?;
    Some(data.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_images_smaller_and_refuses_the_rest() {
        let icon = include_bytes!("../../icons/128x128.png");
        assert!(is_image(icon));
        let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
        let small = thumbnail(&icons.join("128x128.png"), 32).unwrap();
        // Width and height in the header of a PNG.
        assert_eq!(&small[16..24], [0, 0, 0, 32, 0, 0, 0, 32]);
        assert!(!is_image(b"not an image"));
        assert_eq!(thumbnail(&icons.join("icon.svg"), 32), None);
    }
}

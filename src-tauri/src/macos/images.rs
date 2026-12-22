//! Small PNG versions of images and icons, for the interface.

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage};
use objc2_core_foundation::{CFData, CFDictionary, CFRetained, CFString};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_image_io::{
    CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform,
    kCGImageSourceThumbnailMaxPixelSize,
};

fn source(data: &[u8]) -> Option<CFRetained<CGImageSource>> {
    unsafe { CGImageSource::with_data(&CFData::from_bytes(data), None) }
}

pub fn is_image(data: &[u8]) -> bool {
    source(data).is_some_and(|source| unsafe { source.count() } > 0)
}

/// Fits the image in a square of `size` pixels.
pub fn thumbnail(data: &[u8], size: i32) -> Option<Vec<u8>> {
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
    png(&*unsafe { source(data)?.thumbnail_at_index(0, Some(options)) }?)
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
        let small = thumbnail(icon, 32).unwrap();
        // Width and height in the header of a PNG.
        assert_eq!(&small[16..24], [0, 0, 0, 32, 0, 0, 0, 32]);
        assert!(!is_image(b"not an image"));
        assert_eq!(thumbnail(b"not an image", 32), None);
    }
}

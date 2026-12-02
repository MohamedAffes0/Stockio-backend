//! Re-encodes uploaded images as lossy WebP.

use std::{
    io::Cursor,
    num::NonZero,
    sync::{Arc, LazyLock},
    thread,
};

use axum::{body::Bytes, http::StatusCode};
use futures_util::future::join_all;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, imageops::FilterType};
use tokio::sync::Semaphore;
use webp::Encoder;

use crate::errors::internal_error;

/// Larger images are resized, aspect ratio preserved.
const MAX_DIMENSION: u32 = 1920;
/// Larger sources are rejected, to bound the memory used for decoding.
const MAX_SOURCE_DIMENSION: u32 = 8000;

/// One compression per core, all requests together: a decoded image is large.
static SLOTS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| {
    let cores = thread::available_parallelism().map_or(4, NonZero::get);
    Arc::new(Semaphore::new(cores))
});

/// Larger images get a stronger compression since the loss is less noticeable.
fn adaptive_quality(width: u32, height: u32) -> f32 {
    match width * height {
        0..=307_200 => 90.0,         // up to 640x480
        307_201..=921_600 => 55.0,   // up to 1280x720
        921_601..=2_073_600 => 25.0, // up to 1920x1080
        _ => 10.0,
    }
}

/// Decodes a JPEG, PNG, GIF (first frame) or WebP image, whatever its name or
/// declared type, and returns it as WebP.
pub fn compress_to_webp(bytes: &[u8]) -> Result<Vec<u8>, image::ImageError> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_DIMENSION);
    limits.max_image_height = Some(MAX_SOURCE_DIMENSION);
    reader.limits(limits);

    let mut decoder = reader.into_decoder()?;
    // Re-encoding drops EXIF, so apply the orientation of phone photos first.
    let orientation = decoder.orientation()?;
    let mut img = DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);

    if img.width() > MAX_DIMENSION || img.height() > MAX_DIMENSION {
        img = img.resize(MAX_DIMENSION, MAX_DIMENSION, FilterType::Lanczos3);
    }

    let (width, height) = (img.width(), img.height());
    let quality = adaptive_quality(width, height);
    let encoded = if img.color().has_alpha() {
        Encoder::from_rgba(&img.to_rgba8(), width, height).encode(quality)
    } else {
        Encoder::from_rgb(&img.to_rgb8(), width, height).encode(quality)
    };
    Ok(encoded.to_vec())
}

/// Compresses the images in parallel and returns them in the same order.
/// `422` if one of them cannot be read.
pub async fn compress_all(images: Vec<Bytes>) -> Result<Vec<Vec<u8>>, StatusCode> {
    join_all(images.into_iter().map(compress_in_background))
        .await
        .into_iter()
        .collect()
}

/// Runs one compression on the blocking thread pool, once a slot is free.
async fn compress_in_background(bytes: Bytes) -> Result<Vec<u8>, StatusCode> {
    let permit = SLOTS
        .clone()
        .acquire_owned()
        .await
        .map_err(internal_error)?;
    tokio::task::spawn_blocking(move || {
        // Released when the work ends, even if the request is dropped before.
        let _permit = permit;
        compress_to_webp(&bytes)
    })
    .await
    .map_err(internal_error)?
    .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, RgbaImage};

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        RgbaImage::new(width, height)
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn resizes_and_converts_to_webp() {
        let webp = compress_to_webp(&png(3840, 1000)).unwrap();
        assert_eq!(image::guess_format(&webp).unwrap(), ImageFormat::WebP);

        let img = image::load_from_memory(&webp).unwrap();
        assert_eq!((img.width(), img.height()), (1920, 500));
        assert!(img.color().has_alpha());
    }

    #[tokio::test]
    async fn compresses_a_batch_in_order() {
        // The first image is the slowest to compress.
        let images = [900, 20, 300].map(|width| Bytes::from(png(width, 10)));

        let widths: Vec<u32> = compress_all(images.to_vec())
            .await
            .unwrap()
            .iter()
            .map(|webp| image::load_from_memory(webp).unwrap().width())
            .collect();
        assert_eq!(widths, [900, 20, 300]);
    }

    #[tokio::test]
    async fn rejects_a_batch_with_a_bad_file() {
        let images = vec![Bytes::from(png(10, 10)), Bytes::from_static(b"text")];
        let result = compress_all(images).await;
        assert_eq!(result, Err(StatusCode::UNPROCESSABLE_ENTITY));
    }

    #[test]
    fn rejects_other_files() {
        assert!(compress_to_webp(b"not an image").is_err());
    }
}

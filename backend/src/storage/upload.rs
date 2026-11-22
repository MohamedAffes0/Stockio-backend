//! Reads the images of a `multipart/form-data` request.

use axum::{extract::Multipart, http::StatusCode};

use super::compress::compress_all;

/// Maximum size of one uploaded file.
pub const MAX_FILE_SIZE: usize = 5 * 1024 * 1024;

/// Returns the files of the `images` fields, compressed to WebP.
/// `422` without any, with more than `max` or with an unreadable one,
/// `413` for a file that is too large.
pub async fn read_images(mut multipart: Multipart, max: usize) -> Result<Vec<Vec<u8>>, StatusCode> {
    let mut images = Vec::new();

    while let Some(field) = multipart.next_field().await.map_err(|e| e.status())? {
        if field.name() != Some("images") {
            continue;
        }
        if images.len() == max {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let data = field.bytes().await.map_err(|e| e.status())?;
        if data.len() > MAX_FILE_SIZE {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }

        images.push(data);
    }

    if images.is_empty() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    // Only once every file has been accepted.
    compress_all(images).await
}

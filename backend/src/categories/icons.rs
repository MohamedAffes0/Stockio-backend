//! Icon files of the categories.

use axum::{body::Bytes, http::StatusCode};

use crate::{errors::internal_error, storage::local::LocalStorage};

const FOLDER: &str = "categories";

/// Writes the icon, if any, and returns its public URL.
pub async fn save(
    storage: &LocalStorage,
    icon: Option<&Bytes>,
) -> Result<Option<String>, StatusCode> {
    let Some(data) = icon else {
        return Ok(None);
    };
    storage
        .save(FOLDER, "svg", data)
        .await
        .map(Some)
        .map_err(internal_error)
}

/// Removes a file no longer recorded, if any.
pub async fn delete(storage: &LocalStorage, url: Option<String>) {
    if let Some(url) = url {
        storage.delete_all(&[url]).await;
    }
}

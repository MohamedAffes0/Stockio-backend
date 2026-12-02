//! `/products/{id}/images`: listing (public), upload and deletion (admin).

use axum::{
    Json,
    extract::{Multipart, Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

#[cfg(feature = "openapi")]
use super::dtos::ProductImagesForm;
use super::repository;
use crate::{
    auth::extractor::AuthenticatedUser,
    errors::{database_error, internal_error},
    storage::{local::LocalStorage, upload::read_images},
    users::models::Role,
};

pub const MAX_IMAGES: usize = 10;
const FOLDER: &str = "products";

/// `GET /products/{id}/images`: image URLs of a product, main one first. `404`
/// for an inactive product, except for admins.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/products/{id}/images",
        tag = "Product images",
        params(("id" = i64, Path, description = "Product id")),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Image URLs, main one first", body = [String]),
            (status = 401, description = "Invalid access token"),
            (status = 404, description = "Unknown product, or inactive one"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_images(
    State(pool): State<PgPool>,
    user: Option<AuthenticatedUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<String>>, StatusCode> {
    let is_admin = user.is_some_and(|user| user.require(Role::Admin).is_ok());
    repository::find_visible_images(&pool, id, is_admin)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// `POST /products/{id}/images`: adds images, 10 per product at most (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/products/{id}/images",
        tag = "Product images",
        params(("id" = i64, Path, description = "Product id")),
        request_body(content = ProductImagesForm, content_type = "multipart/form-data"),
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "All the image URLs of the product", body = [String]),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown product"),
            (status = 413, description = "File larger than 5 MB"),
            (status = 422, description = "No image, unreadable file or more than 10 images"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn upload_images(
    State(pool): State<PgPool>,
    State(storage): State<LocalStorage>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    multipart: Multipart,
) -> Result<(StatusCode, Json<Vec<String>>), StatusCode> {
    user.require(Role::Admin)?;
    // Checked before spending time on compression.
    repository::find_images(&pool, id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let files = read_images(multipart, MAX_IMAGES).await?;

    let mut urls = Vec::with_capacity(files.len());
    let result = save_images(&pool, &storage, id, &files, &mut urls).await;
    if result.is_err() {
        // Nothing was recorded: do not leave orphan files.
        storage.delete_all(&urls).await;
    }
    Ok((StatusCode::CREATED, Json(result?)))
}

/// Writes the files and records them; `urls` receives the files written.
async fn save_images(
    pool: &PgPool,
    storage: &LocalStorage,
    product_id: i64,
    files: &[Vec<u8>],
    urls: &mut Vec<String>,
) -> Result<Vec<String>, StatusCode> {
    let mut tx = pool.begin().await.map_err(database_error)?;
    let mut images = repository::lock_images(&mut tx, product_id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    if images.len() + files.len() > MAX_IMAGES {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    storage
        .save_all(FOLDER, files, urls)
        .await
        .map_err(internal_error)?;
    images.extend_from_slice(urls);
    repository::set_images(&mut tx, product_id, &images)
        .await
        .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;
    Ok(images)
}

/// `DELETE /products/{id}/images/{file}`: removes one image (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/products/{id}/images/{file}",
        tag = "Product images",
        params(
            ("id" = i64, Path, description = "Product id"),
            ("file" = String, Path, description = "Last segment of the image URL")
        ),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Image deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "No such image for this product"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_image(
    State(pool): State<PgPool>,
    State(storage): State<LocalStorage>,
    user: AuthenticatedUser,
    Path((id, file)): Path<(i64, String)>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;
    let url = format!("/uploads/{FOLDER}/{file}");

    let mut tx = pool.begin().await.map_err(database_error)?;
    let mut images = repository::lock_images(&mut tx, id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    // Only a URL recorded for this product may be deleted from disk.
    let index = images
        .iter()
        .position(|image| *image == url)
        .ok_or(StatusCode::NOT_FOUND)?;
    images.remove(index);
    repository::set_images(&mut tx, id, &images)
        .await
        .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;

    // After the commit, so that a rollback never loses a file.
    storage.delete_all(&[url]).await;
    Ok(StatusCode::NO_CONTENT)
}

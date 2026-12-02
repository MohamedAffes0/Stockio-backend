//! Creation, update and deletion of categories (admin).

use axum::{
    Json,
    extract::{Multipart, Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

#[cfg(feature = "openapi")]
use super::dtos::CategoryUpload;
use super::{form::read_form, icons, models::Category, repository};
use crate::{
    auth::extractor::AuthenticatedUser, errors::database_error, storage::local::LocalStorage,
    users::models::Role,
};

/// `POST /categories`: creates a category, with its icon if sent (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/categories",
        tag = "Categories",
        request_body(content = CategoryUpload, content_type = "multipart/form-data"),
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created category", body = Category),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "Name already used"),
            (status = 413, description = "Icon larger than 64 KB"),
            (status = 422, description = "Missing or blank name, or invalid icon"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_category(
    State(pool): State<PgPool>,
    State(storage): State<LocalStorage>,
    user: AuthenticatedUser,
    multipart: Multipart,
) -> Result<(StatusCode, Json<Category>), StatusCode> {
    user.require(Role::Admin)?;
    let form = read_form(multipart).await?;
    let icon = icons::save(&storage, form.icon.as_ref()).await?;

    match repository::insert(&pool, &form.name, icon.as_deref()).await {
        Ok(category) => Ok((StatusCode::CREATED, Json(category))),
        Err(error) => {
            // Nothing was recorded: do not leave an orphan file.
            icons::delete(&storage, icon).await;
            Err(database_error(error))
        }
    }
}

/// `PUT /categories/{id}`: renames a category and replaces its icon if one is
/// sent (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/categories/{id}",
        tag = "Categories",
        params(("id" = i32, Path, description = "Category id")),
        request_body(content = CategoryUpload, content_type = "multipart/form-data"),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved category", body = Category),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown category"),
            (status = 409, description = "Name already used"),
            (status = 413, description = "Icon larger than 64 KB"),
            (status = 422, description = "Missing or blank name, or invalid icon"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_category(
    State(pool): State<PgPool>,
    State(storage): State<LocalStorage>,
    user: AuthenticatedUser,
    Path(id): Path<i32>,
    multipart: Multipart,
) -> Result<Json<Category>, StatusCode> {
    user.require(Role::Admin)?;
    let form = read_form(multipart).await?;
    let icon = icons::save(&storage, form.icon.as_ref()).await?;

    match repository::update(&pool, id, &form.name, icon.as_deref()).await {
        Ok(Some((category, former))) => {
            if icon.is_some() {
                icons::delete(&storage, former).await;
            }
            Ok(Json(category))
        }
        Ok(None) => {
            icons::delete(&storage, icon).await;
            Err(StatusCode::NOT_FOUND)
        }
        Err(error) => {
            icons::delete(&storage, icon).await;
            Err(database_error(error))
        }
    }
}

/// `DELETE /categories/{id}`: removes an unused category (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/categories/{id}",
        tag = "Categories",
        params(("id" = i32, Path, description = "Category id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Category deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown category"),
            (status = 409, description = "Used by products or client interests"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_category(
    State(pool): State<PgPool>,
    State(storage): State<LocalStorage>,
    user: AuthenticatedUser,
    Path(id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;

    // The foreign keys refuse a category still in use (`409`).
    let icon = repository::delete(&pool, id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    icons::delete(&storage, icon).await;
    Ok(StatusCode::NO_CONTENT)
}

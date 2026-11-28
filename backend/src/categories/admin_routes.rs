//! Creation, update and deletion of categories (admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{dtos::CategoryInput, models::Category, repository, validation::icon_name};
use crate::{
    auth::extractor::AuthenticatedUser,
    errors::database_error,
    users::{models::Role, validation::required},
};

/// `POST /categories`: creates a category (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/categories",
        tag = "Categories",
        request_body = CategoryInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created category", body = Category),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "Name already used"),
            (status = 422, description = "Missing or blank name, or invalid icon"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_category(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(input): Json<CategoryInput>,
) -> Result<(StatusCode, Json<Category>), StatusCode> {
    user.require(Role::Admin)?;
    let name = required(&input.name)?;
    let icon = icon_name(input.icon.as_deref())?;

    let category = repository::insert(&pool, name, icon)
        .await
        .map_err(database_error)?;
    Ok((StatusCode::CREATED, Json(category)))
}

/// `PUT /categories/{id}`: replaces the name and icon of a category (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/categories/{id}",
        tag = "Categories",
        params(("id" = i32, Path, description = "Category id")),
        request_body = CategoryInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved category", body = Category),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown category"),
            (status = 409, description = "Name already used"),
            (status = 422, description = "Missing or blank name, or invalid icon"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_category(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i32>,
    Json(input): Json<CategoryInput>,
) -> Result<Json<Category>, StatusCode> {
    user.require(Role::Admin)?;
    let name = required(&input.name)?;
    let icon = icon_name(input.icon.as_deref())?;

    repository::update(&pool, id, name, icon)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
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
    user: AuthenticatedUser,
    Path(id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;

    // The foreign keys refuse a category still in use (`409`).
    if repository::delete(&pool, id)
        .await
        .map_err(database_error)?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

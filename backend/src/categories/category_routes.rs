//! `GET /categories` and `GET /categories/{id}`: public.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{models::Category, repository};
use crate::errors::database_error;

/// `GET /categories`: needed to choose a product category.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/categories",
        tag = "Categories",
        responses(
            (status = 200, description = "Categories ordered by id", body = [Category]),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_categories(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Category>>, StatusCode> {
    repository::list(&pool)
        .await
        .map(Json)
        .map_err(database_error)
}

/// `GET /categories/{id}`: one category.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/categories/{id}",
        tag = "Categories",
        params(("id" = i32, Path, description = "Category id")),
        responses(
            (status = 200, description = "Category", body = Category),
            (status = 404, description = "Unknown category"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_category(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Category>, StatusCode> {
    repository::find(&pool, id)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

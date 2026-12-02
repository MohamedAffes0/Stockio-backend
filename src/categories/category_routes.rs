//! `GET /categories` and `GET /categories/{id}`: public.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{models::Category, repository};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `GET /categories`: needed to choose a product category. An admin also gets
/// the `product_count` of each.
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
    user: Option<AuthenticatedUser>,
) -> Result<Json<Vec<Category>>, StatusCode> {
    let is_admin = user.is_some_and(|user| user.role == Role::Admin);
    let categories = if is_admin {
        repository::list_counted(&pool).await
    } else {
        repository::list(&pool).await
    };
    categories.map(Json).map_err(database_error)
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

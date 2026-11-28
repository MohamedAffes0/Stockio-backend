//! `GET /products/{id}/reviews`: public.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{ListReviewsQuery, ReviewList},
    repository,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

/// `GET /products/{id}/reviews`: ratings of a product and their average, with
/// the caller's own for a client.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/products/{id}/reviews",
        tag = "Reviews",
        params(("id" = i64, Path, description = "Product id"), ListReviewsQuery),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Reviews", body = ReviewList),
            (status = 401, description = "Invalid access token"),
            (status = 404, description = "Unknown or inactive product"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_reviews(
    State(pool): State<PgPool>,
    user: Option<AuthenticatedUser>,
    Path(id): Path<i64>,
    Query(query): Query<ListReviewsQuery>,
) -> Result<Json<ReviewList>, StatusCode> {
    // As for the product itself, only admins see the inactive ones.
    let is_admin = user.as_ref().is_some_and(|user| user.role == Role::Admin);
    if !repository::product_exists(&pool, id, is_admin)
        .await
        .map_err(database_error)?
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let items = repository::list(&pool, id, limit, offset)
        .await
        .map_err(database_error)?;
    let (total, average, distribution) = repository::summary(&pool, id)
        .await
        .map_err(database_error)?;
    let own_rating = match user.filter(|user| user.role == Role::Client) {
        Some(user) => repository::rating_of(&pool, user.user_id, id)
            .await
            .map_err(database_error)?,
        None => None,
    };
    Ok(Json(ReviewList {
        average,
        total,
        distribution,
        own_rating,
        items,
    }))
}

//! Writing a review (client) and removing one (author or admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Review, ReviewRequest},
    repository,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `PUT /products/{id}/review`: creates or changes the client's review.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/products/{id}/review",
        tag = "Reviews",
        params(("id" = i64, Path, description = "Product id")),
        request_body = ReviewRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved review", body = Review),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client, or product never received"),
            (status = 422, description = "Rating outside 1..5"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn put_review(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(product_id): Path<i64>,
    Json(request): Json<ReviewRequest>,
) -> Result<Json<Review>, StatusCode> {
    user.require(Role::Client)?;
    if !(1..=5).contains(&request.rating) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if !repository::has_received(&pool, user.user_id, product_id)
        .await
        .map_err(database_error)?
    {
        return Err(StatusCode::FORBIDDEN);
    }
    repository::save(&pool, user.user_id, product_id, request.rating)
        .await
        .map(Json)
        .map_err(database_error)
}

/// `DELETE /reviews/{id}`: by its author or an admin.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/reviews/{id}",
        tag = "Reviews",
        params(("id" = i64, Path, description = "Review id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Review deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Carrier account"),
            (status = 404, description = "Unknown review, or another client's"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_review(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let author = match user.role {
        Role::Admin => None,
        Role::Client => Some(user.user_id),
        Role::Carrier => return Err(StatusCode::FORBIDDEN),
    };
    if repository::delete(&pool, id, author)
        .await
        .map_err(database_error)?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

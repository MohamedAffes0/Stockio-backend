//! Creation, replacement and deletion of promotions (admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Promotion, PromotionInput},
    repository,
    validation::validate,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// An unknown product is an invalid field, not a conflict.
fn save_error(error: sqlx::Error) -> StatusCode {
    match error.as_database_error() {
        Some(e) if e.is_foreign_key_violation() => StatusCode::UNPROCESSABLE_ENTITY,
        _ => database_error(error),
    }
}

/// `POST /promotions`: discounts a product for a period (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/promotions",
        tag = "Promotions",
        request_body = PromotionInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created promotion", body = Promotion),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 422, description = "Invalid percentage or period, or unknown product"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_promotion(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(input): Json<PromotionInput>,
) -> Result<(StatusCode, Json<Promotion>), StatusCode> {
    user.require(Role::Admin)?;
    validate(&input)?;

    let row = repository::insert(&pool, &input)
        .await
        .map_err(save_error)?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

/// `PUT /promotions/{id}`: replaces a promotion (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/promotions/{id}",
        tag = "Promotions",
        params(("id" = i64, Path, description = "Promotion id")),
        request_body = PromotionInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved promotion", body = Promotion),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown promotion"),
            (status = 422, description = "Invalid percentage or period, or unknown product"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_promotion(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(input): Json<PromotionInput>,
) -> Result<Json<Promotion>, StatusCode> {
    user.require(Role::Admin)?;
    validate(&input)?;

    repository::update(&pool, id, &input)
        .await
        .map_err(save_error)?
        .map(|row| Json(row.into()))
        .ok_or(StatusCode::NOT_FOUND)
}

/// `DELETE /promotions/{id}`: removes a promotion (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/promotions/{id}",
        tag = "Promotions",
        params(("id" = i64, Path, description = "Promotion id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Promotion deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown promotion"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_promotion(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;

    if repository::delete(&pool, id)
        .await
        .map_err(database_error)?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

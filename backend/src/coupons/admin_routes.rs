//! Creation, replacement and deletion of coupons (admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Coupon, CouponInput},
    repository,
    validation::validate,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// An unknown client is an invalid field, not a conflict.
pub(super) fn save_error(error: sqlx::Error) -> StatusCode {
    match error.as_database_error() {
        Some(e) if e.is_foreign_key_violation() => StatusCode::UNPROCESSABLE_ENTITY,
        _ => database_error(error),
    }
}

/// `POST /coupons`: creates a public or personal coupon (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/coupons",
        tag = "Coupons",
        request_body = CouponInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created coupon", body = Coupon),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "Code already used"),
            (status = 422, description = "Invalid field, or unknown client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_coupon(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(input): Json<CouponInput>,
) -> Result<(StatusCode, Json<Coupon>), StatusCode> {
    user.require(Role::Admin)?;
    let input = validate(input)?;

    let row = repository::insert(&pool, &input)
        .await
        .map_err(save_error)?;
    Ok((StatusCode::CREATED, Json(Coupon::new(row, true))))
}

/// `PUT /coupons/{id}`: replaces a coupon; past orders keep their amounts (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/coupons/{id}",
        tag = "Coupons",
        params(("id" = i64, Path, description = "Coupon id")),
        request_body = CouponInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved coupon", body = Coupon),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown coupon"),
            (status = 409, description = "Code already used"),
            (status = 422, description = "Invalid field, or unknown client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_coupon(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(input): Json<CouponInput>,
) -> Result<Json<Coupon>, StatusCode> {
    user.require(Role::Admin)?;
    let input = validate(input)?;

    repository::update(&pool, id, &input)
        .await
        .map_err(save_error)?
        .map(|row| Json(Coupon::new(row, true)))
        .ok_or(StatusCode::NOT_FOUND)
}

/// `DELETE /coupons/{id}`: removes a coupon no order refers to (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/coupons/{id}",
        tag = "Coupons",
        params(("id" = i64, Path, description = "Coupon id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Coupon deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown coupon"),
            (status = 409, description = "Used by an order: change its end date instead"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_coupon(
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

//! Giving a confirmed order to a carrier, or changing the plan (admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use rust_decimal::Decimal;
use sqlx::PgPool;

use super::{
    delivery_routes::load,
    dtos::{AssignRequest, Plan},
    models::Delivery,
    repository::Scope,
    write_repository,
};
use crate::{
    auth::extractor::AuthenticatedUser, errors::database_error, orders::status_repository,
    users::models::Role,
};

/// The distance must fit `NUMERIC(7,1)` without being rounded.
fn validate(plan: &Plan) -> Result<(), StatusCode> {
    let valid = plan.distance_km.is_none_or(|km| {
        km >= Decimal::ZERO && km < Decimal::from(1_000_000) && km.normalize().scale() <= 1
    });
    if valid {
        Ok(())
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    }
}

/// A missing carrier is an invalid field, not a conflict.
fn plan_error(error: sqlx::Error) -> StatusCode {
    match error.as_database_error() {
        Some(e) if e.is_foreign_key_violation() => StatusCode::UNPROCESSABLE_ENTITY,
        _ => database_error(error),
    }
}

/// `POST /deliveries`: assigns a confirmed order to a carrier.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/deliveries",
        tag = "Deliveries",
        request_body = AssignRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created delivery", body = Delivery),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "Order not confirmed, or already assigned"),
            (status = 422, description = "Unknown order or carrier, or invalid field"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn assign(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(request): Json<AssignRequest>,
) -> Result<(StatusCode, Json<Delivery>), StatusCode> {
    user.require(Role::Admin)?;
    validate(&request.plan)?;

    let mut tx = pool.begin().await.map_err(database_error)?;
    let status = status_repository::lock_status(&mut tx, request.order_id, None)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    if status != "confirmed" {
        return Err(StatusCode::CONFLICT);
    }
    let id = write_repository::insert(&mut tx, request.order_id, &request.plan)
        .await
        .map_err(plan_error)?;
    tx.commit().await.map_err(database_error)?;

    let delivery = load(&pool, id, Scope::default()).await?;
    Ok((StatusCode::CREATED, delivery))
}

/// `PUT /deliveries/{id}`: other carrier or date, before the departure.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/deliveries/{id}",
        tag = "Deliveries",
        params(("id" = i64, Path, description = "Delivery id")),
        request_body = Plan,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved delivery", body = Delivery),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown delivery"),
            (status = 409, description = "The delivery has already left"),
            (status = 422, description = "Unknown carrier or invalid field"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn replan(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(plan): Json<Plan>,
) -> Result<Json<Delivery>, StatusCode> {
    user.require(Role::Admin)?;
    validate(&plan)?;

    if !write_repository::replan(&pool, id, &plan)
        .await
        .map_err(plan_error)?
    {
        // Unknown (`404` from `load`) or no longer `assigned`.
        let _ = load(&pool, id, Scope::default()).await?;
        return Err(StatusCode::CONFLICT);
    }
    load(&pool, id, Scope::default()).await
}

//! Progress of a delivery (its carrier or an admin) and rating by the client.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    delivery_routes::load,
    dtos::{ProgressRequest, RatingRequest},
    models::{Delivery, DeliveryStatus},
    repository::Scope,
    risk, write_repository,
};
use crate::{
    alerts::repository as alerts,
    auth::extractor::AuthenticatedUser,
    errors::database_error,
    ml::client::MlClient,
    orders::{models::OrderStatus, status_repository},
    users::models::Role,
};

/// `PUT /deliveries/{id}/status`: `in_transit`, then `delivered` or `failed`.
/// The order follows: shipped, then delivered (and paid) or returned.
/// Leaving asks the ML service for the delay risk; ending closes the delay alert.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/deliveries/{id}/status",
        tag = "Deliveries",
        params(("id" = i64, Path, description = "Delivery id")),
        request_body = ProgressRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Updated delivery", body = Delivery),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Client account"),
            (status = 404, description = "Unknown delivery, or another carrier's"),
            (status = 409, description = "Step not allowed from the current status"),
            (status = 422, description = "Unknown value, or failure without a reason"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_progress(
    State(pool): State<PgPool>,
    State(ml): State<MlClient>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<ProgressRequest>,
) -> Result<Json<Delivery>, StatusCode> {
    let carrier_id = match user.role {
        Role::Admin => None,
        Role::Carrier => Some(user.user_id),
        Role::Client => return Err(StatusCode::FORBIDDEN),
    };
    if request.status == DeliveryStatus::Failed && request.delay_reason.is_none() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let previous = request.status.previous().ok_or(StatusCode::CONFLICT)?;
    let order_status = match request.status {
        DeliveryStatus::InTransit => OrderStatus::Shipped,
        DeliveryStatus::Delivered => OrderStatus::Delivered,
        _ => OrderStatus::Returned,
    };

    let mut tx = pool.begin().await.map_err(database_error)?;
    let order_id = write_repository::order_of(&mut tx, id, carrier_id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    // The order is always locked first, as in the order routes.
    let order = status_repository::lock_status(&mut tx, order_id, None)
        .await
        .map_err(database_error)?;
    let current = write_repository::lock_status(&mut tx, id)
        .await
        .map_err(database_error)?;
    let expected_order = match previous {
        DeliveryStatus::Assigned => "confirmed",
        _ => "shipped",
    };
    if current.as_deref() != Some(previous.as_str()) || order.as_deref() != Some(expected_order) {
        return Err(StatusCode::CONFLICT);
    }

    write_repository::set_status(&mut tx, id, request.status, request.delay_reason)
        .await
        .map_err(database_error)?;
    status_repository::apply(&mut tx, order_id, order_status)
        .await
        .map_err(database_error)?;
    // Does nothing unless the delivery has just ended.
    alerts::resolve_ended_delivery(&mut *tx, id)
        .await
        .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;

    // After the commit: the ML service reads the departure date.
    if request.status == DeliveryStatus::InTransit {
        risk::score_in_background(pool.clone(), ml, id);
    }

    let scope = Scope {
        carrier_id,
        ..Scope::default()
    };
    load(&pool, id, scope).await
}

/// `PUT /deliveries/{id}/rating`: the client rates a delivery they received.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/deliveries/{id}/rating",
        tag = "Deliveries",
        params(("id" = i64, Path, description = "Delivery id")),
        request_body = RatingRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Rated delivery", body = Delivery),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 404, description = "Unknown delivery"),
            (status = 409, description = "Not delivered yet"),
            (status = 422, description = "Rating outside 1..5"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn rate_delivery(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<RatingRequest>,
) -> Result<Json<Delivery>, StatusCode> {
    user.require(Role::Client)?;
    if !(1..=5).contains(&request.rating) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let scope = Scope {
        client_id: Some(user.user_id),
        ..Scope::default()
    };
    if !write_repository::rate(&pool, id, user.user_id, request.rating)
        .await
        .map_err(database_error)?
    {
        let _ = load(&pool, id, scope).await?;
        return Err(StatusCode::CONFLICT);
    }
    load(&pool, id, scope).await
}

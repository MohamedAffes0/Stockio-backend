//! Cancellation (client or admin) and status changes (admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{OrderDetails, UpdateStatusRequest},
    models::OrderStatus,
    order_routes::{load_order, owner},
    status_repository,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `409` if the order cannot go from its current status to `next`.
async fn change_status(
    pool: &PgPool,
    id: i64,
    owner: Option<i64>,
    next: OrderStatus,
) -> Result<Json<OrderDetails>, StatusCode> {
    let mut tx = pool.begin().await.map_err(database_error)?;
    let current = status_repository::lock_status(&mut tx, id, owner)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let allowed = [
        OrderStatus::Pending,
        OrderStatus::Confirmed,
        OrderStatus::Shipped,
        OrderStatus::Delivered,
    ]
    .into_iter()
    .any(|status| status.as_str() == current && status.can_become(next));
    if !allowed {
        return Err(StatusCode::CONFLICT);
    }
    // With a delivery, these steps come from the delivery routes.
    let driven_by_delivery = matches!(next, OrderStatus::Shipped | OrderStatus::Delivered)
        || (next == OrderStatus::Returned && current == "shipped");
    if driven_by_delivery
        && status_repository::has_delivery(&mut tx, id)
            .await
            .map_err(database_error)?
    {
        return Err(StatusCode::CONFLICT);
    }
    status_repository::apply(&mut tx, id, next)
        .await
        .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;

    load_order(pool, id, owner).await.map(Json)
}

/// `POST /orders/{id}/cancel`: possible until the order is shipped.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/orders/{id}/cancel",
        tag = "Orders",
        params(("id" = i64, Path, description = "Order id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Cancelled order", body = OrderDetails),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Carrier account"),
            (status = 404, description = "Unknown order"),
            (status = 409, description = "Already shipped or closed"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn cancel_order(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<OrderDetails>, StatusCode> {
    change_status(&pool, id, owner(&user)?, OrderStatus::Cancelled).await
}

/// `PUT /orders/{id}/status`: moves the order to its next step (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/orders/{id}/status",
        tag = "Orders",
        params(("id" = i64, Path, description = "Order id")),
        request_body = UpdateStatusRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Updated order", body = OrderDetails),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown order"),
            (status = 409, description = "Step not allowed, or handled by the delivery of the order"),
            (status = 422, description = "Unknown status"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_status(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<UpdateStatusRequest>,
) -> Result<Json<OrderDetails>, StatusCode> {
    user.require(Role::Admin)?;
    change_status(&pool, id, None, request.status).await
}

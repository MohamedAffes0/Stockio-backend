//! `GET /orders/counts`: how many orders are in each status (admin).

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{admin_repository, dtos::OrderCounts};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `GET /orders/counts`: numbers beside the filters of the orders (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/orders/counts",
        tag = "Orders",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Orders per status", body = OrderCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_orders(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<OrderCounts>, StatusCode> {
    user.require(Role::Admin)?;
    admin_repository::counts(&pool)
        .await
        .map(Json)
        .map_err(database_error)
}

//! `GET /deliveries/counts`: numbers beside the tabs of the deliveries (admin).

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{dtos::DeliveryCounts, repository};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `GET /deliveries/counts`: deliveries per tab, and orders to assign (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/deliveries/counts",
        tag = "Deliveries",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Counts", body = DeliveryCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_deliveries(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<DeliveryCounts>, StatusCode> {
    user.require(Role::Admin)?;
    repository::counts(&pool)
        .await
        .map(Json)
        .map_err(database_error)
}

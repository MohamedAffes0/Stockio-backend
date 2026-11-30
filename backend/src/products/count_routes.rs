//! `GET /products/counts`: how many products are in each state (admin).

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{dtos::ProductCounts, product_repository};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `GET /products/counts`: numbers beside the filters of the catalogue (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/products/counts",
        tag = "Products",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Products per state", body = ProductCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_products(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<ProductCounts>, StatusCode> {
    user.require(Role::Admin)?;
    product_repository::count_states(&pool)
        .await
        .map(Json)
        .map_err(database_error)
}

//! `GET /stats/overview`, `/stats/sales` and `/stats/top-products` (admin).

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Overview, PeriodQuery, SalesSeries, TopProducts, TopProductsQuery},
    period::Period,
    repository,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PRODUCTS: i64 = 10;
const MAX_PRODUCTS: i64 = 50;

/// `GET /stats/overview`: orders and sales of a period, and the state now (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/stats/overview",
        tag = "Statistics",
        params(PeriodQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Dashboard figures", body = Overview),
            (status = 400, description = "Invalid parameter"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 422, description = "`from` after `to`, or more than 366 days"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn overview(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<Overview>, StatusCode> {
    user.require(Role::Admin)?;
    let period = Period::resolve(&pool, query.from, query.to).await?;

    let orders = repository::order_figures(&pool, period)
        .await
        .map_err(database_error)?;
    let new_clients = repository::new_clients(&pool, period)
        .await
        .map_err(database_error)?;
    let current = repository::current_state(&pool)
        .await
        .map_err(database_error)?;
    Ok(Json(Overview {
        from: period.from,
        to: period.to,
        orders,
        new_clients,
        current,
    }))
}

/// `GET /stats/sales`: sales day by day, for a chart (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/stats/sales",
        tag = "Statistics",
        params(PeriodQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Daily sales", body = SalesSeries),
            (status = 400, description = "Invalid parameter"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 422, description = "`from` after `to`, or more than 366 days"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn daily_sales(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<SalesSeries>, StatusCode> {
    user.require(Role::Admin)?;
    let period = Period::resolve(&pool, query.from, query.to).await?;

    let items = repository::daily_sales(&pool, period)
        .await
        .map_err(database_error)?;
    Ok(Json(SalesSeries {
        from: period.from,
        to: period.to,
        items,
    }))
}

/// `GET /stats/top-products`: best selling products of a period (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/stats/top-products",
        tag = "Statistics",
        params(TopProductsQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Best selling products", body = TopProducts),
            (status = 400, description = "Invalid parameter"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 422, description = "`from` after `to`, or more than 366 days"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn top_products(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<TopProductsQuery>,
) -> Result<Json<TopProducts>, StatusCode> {
    user.require(Role::Admin)?;
    let period = Period::resolve(&pool, query.from, query.to).await?;
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PRODUCTS)
        .clamp(1, MAX_PRODUCTS);

    let items = repository::top_products(&pool, period, limit)
        .await
        .map_err(database_error)?;
    Ok(Json(TopProducts {
        from: period.from,
        to: period.to,
        items,
    }))
}

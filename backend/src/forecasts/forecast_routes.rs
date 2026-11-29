//! `GET /forecasts` and `GET /products/{id}/forecast` (admin).

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::NaiveDate;
use sqlx::PgPool;

use super::{
    dtos::{ForecastList, ListForecastsQuery, ProductForecast, WindowQuery},
    repository::{self, Window},
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_DAYS: i32 = 28;
/// The ML service forecasts 90 days at most.
const MAX_DAYS: i32 = 90;
const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

async fn window(
    pool: &PgPool,
    from: Option<NaiveDate>,
    days: Option<i32>,
) -> Result<Window, StatusCode> {
    Ok(Window {
        from: repository::first_day(pool, from)
            .await
            .map_err(database_error)?,
        days: days.unwrap_or(DEFAULT_DAYS).clamp(1, MAX_DAYS),
    })
}

/// `GET /forecasts`: expected demand per product, most urgent first by default
/// (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/forecasts",
        tag = "Forecasts",
        params(ListForecastsQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Demand per product", body = ForecastList),
            (status = 400, description = "Invalid parameter"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_forecasts(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListForecastsQuery>,
) -> Result<Json<ForecastList>, StatusCode> {
    user.require(Role::Admin)?;
    let window = window(&pool, query.from, query.days).await?;
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let sort = query.sort.unwrap_or_default();
    let items = repository::list(&pool, &window, query.category_id, sort, limit, offset)
        .await
        .map_err(database_error)?;
    let total = repository::count(&pool, &window, query.category_id)
        .await
        .map_err(database_error)?;
    let (last_forecast_date, model_version) =
        repository::latest(&pool).await.map_err(database_error)?;
    Ok(Json(ForecastList {
        from: window.from,
        days: window.days,
        last_forecast_date,
        model_version,
        items,
        total,
    }))
}

/// `GET /products/{id}/forecast`: day by day demand of a product (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/products/{id}/forecast",
        tag = "Forecasts",
        params(("id" = i64, Path, description = "Product id"), WindowQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Daily forecast", body = ProductForecast),
            (status = 400, description = "Invalid parameter"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown product"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn product_forecast(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Query(query): Query<WindowQuery>,
) -> Result<Json<ProductForecast>, StatusCode> {
    user.require(Role::Admin)?;
    if !repository::product_exists(&pool, id)
        .await
        .map_err(database_error)?
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let window = window(&pool, query.from, query.days).await?;

    let items = repository::daily(&pool, id, &window)
        .await
        .map_err(database_error)?;
    Ok(Json(ProductForecast {
        product_id: id,
        from: window.from,
        days: window.days,
        items,
    }))
}

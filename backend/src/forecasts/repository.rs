//! SQL queries on the demand forecasts.

use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::PgPool;

use super::dtos::{DailyForecast, ProductDemand, Sort};

/// Days of a window when the request does not say.
pub const DEFAULT_DAYS: i32 = 28;

/// SQL: `$1` first day, `$2` number of days, `$3` category. Active products only.
macro_rules! in_window {
    () => {
        "FROM demand_forecasts f JOIN products p ON p.id = f.product_id
            WHERE f.target_date >= $1 AND f.target_date < $1 + $2::int
                AND p.is_active AND ($3::int IS NULL OR p.category_id = $3) "
    };
}

pub struct Window {
    pub from: NaiveDate,
    pub days: i32,
}

/// The requested first day, or today for the database.
pub async fn first_day(pool: &PgPool, from: Option<NaiveDate>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar("SELECT COALESCE($1::date, CURRENT_DATE)")
        .bind(from)
        .fetch_one(pool)
        .await
}

/// Last day forecast for any product, and model of the latest computation.
pub async fn latest(pool: &PgPool) -> sqlx::Result<(Option<NaiveDate>, Option<String>)> {
    sqlx::query_as(
        "SELECT MAX(target_date),
                (SELECT model_version FROM demand_forecasts ORDER BY generated_at DESC LIMIT 1)
            FROM demand_forecasts",
    )
    .fetch_one(pool)
    .await
}

pub async fn list(
    pool: &PgPool,
    window: &Window,
    category_id: Option<i32>,
    sort: Sort,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<ProductDemand>> {
    sqlx::query_as(concat!(
        "SELECT p.id AS product_id, p.sku, p.name, p.stock_quantity, p.supplier_lead_days,
                ROUND(SUM(f.predicted_qty)::numeric, 2)::float8 AS predicted_total,
                ROUND(AVG(f.predicted_qty)::numeric, 2)::float8 AS mean_daily,
                ROUND((p.stock_quantity / NULLIF(AVG(f.predicted_qty), 0))::numeric, 1)::float8
                    AS cover_days ",
        in_window!(),
        // `$6` is the sort; descending ones are negated.
        "GROUP BY p.id
            ORDER BY CASE $6
                    WHEN 'demand_desc' THEN -SUM(f.predicted_qty)
                    WHEN 'cover_desc' THEN -(p.stock_quantity / NULLIF(AVG(f.predicted_qty), 0))
                    ELSE p.stock_quantity / NULLIF(AVG(f.predicted_qty), 0)
                END ASC NULLS LAST, p.id
            LIMIT $4 OFFSET $5"
    ))
    .bind(window.from)
    .bind(window.days)
    .bind(category_id)
    .bind(limit)
    .bind(offset)
    .bind(sort.as_str())
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &PgPool, window: &Window, category_id: Option<i32>) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!("SELECT COUNT(DISTINCT p.id) ", in_window!()))
        .bind(window.from)
        .bind(window.days)
        .bind(category_id)
        .fetch_one(pool)
        .await
}

/// Days the stock of each product among `ids` lasts over the next
/// `DEFAULT_DAYS`, as `list` computes it. Products without any expected demand
/// are absent.
pub async fn cover_days(pool: &PgPool, ids: &[i64]) -> sqlx::Result<HashMap<i64, f64>> {
    let rows: Vec<(i64, f64)> = sqlx::query_as(
        "SELECT p.id,
                ROUND((p.stock_quantity / AVG(f.predicted_qty))::numeric, 1)::float8
            FROM demand_forecasts f JOIN products p ON p.id = f.product_id
            WHERE p.id = ANY($1)
                AND f.target_date >= CURRENT_DATE AND f.target_date < CURRENT_DATE + $2::int
            GROUP BY p.id
            HAVING AVG(f.predicted_qty) > 0",
    )
    .bind(ids)
    .bind(DEFAULT_DAYS)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn product_exists(pool: &PgPool, id: i64) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM products WHERE id = $1)")
        .bind(id)
        .fetch_one(pool)
        .await
}

pub async fn daily(
    pool: &PgPool,
    product_id: i64,
    window: &Window,
) -> sqlx::Result<Vec<DailyForecast>> {
    sqlx::query_as(
        "SELECT target_date, predicted_qty, model_version, generated_at FROM demand_forecasts
            WHERE product_id = $1 AND target_date >= $2 AND target_date < $2 + $3::int
            ORDER BY target_date",
    )
    .bind(product_id)
    .bind(window.from)
    .bind(window.days)
    .fetch_all(pool)
    .await
}

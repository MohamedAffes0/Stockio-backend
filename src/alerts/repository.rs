//! SQL queries on the alerts.

use sqlx::{PgExecutor, PgPool};

use super::dtos::Alert;

/// SQL: columns of the alert `a`.
macro_rules! columns {
    () => {
        "SELECT a.id, a.alert_type, a.entity_type, a.entity_id,
                CASE a.entity_type
                    WHEN 'product' THEN (SELECT name FROM products WHERE id = a.entity_id)
                    WHEN 'client' THEN (SELECT full_name FROM users WHERE id = a.entity_id)
                END AS entity_name,
                a.severity, a.message, a.created_at, a.resolved_at,
                CASE a.entity_type WHEN 'product' THEN (
                    SELECT json_build_object(
                            'sku', p.sku,
                            'stock_quantity', p.stock_quantity,
                            'supplier_lead_days', p.supplier_lead_days,
                            'reorder_point', p.reorder_point,
                            'mean_daily', (SELECT AVG(predicted_qty)::float8
                                FROM demand_forecasts WHERE product_id = p.id))
                        FROM products p WHERE p.id = a.entity_id
                ) END AS product,
                CASE a.entity_type WHEN 'delivery' THEN (
                    SELECT json_build_object(
                            'governorate', o.governorate,
                            'carrier_name', u.full_name,
                            'status', d.status,
                            'promised_at', d.promised_at,
                            'distance_km', d.distance_km::float8)
                        FROM deliveries d
                            JOIN orders o ON o.id = d.order_id
                            LEFT JOIN users u ON u.id = d.carrier_id
                        WHERE d.id = a.entity_id
                ) END AS delivery "
    };
}

/// SQL: `$1` type, `$2` severity, `$3` resolved or not, `$4` product.
macro_rules! filtered {
    () => {
        "FROM alerts a
            WHERE ($1::text IS NULL OR a.alert_type = $1)
                AND ($2::text IS NULL OR a.severity = $2)
                AND ($3::bool IS NULL OR (a.resolved_at IS NOT NULL) = $3)
                AND ($4::bigint IS NULL OR (a.entity_type = 'product' AND a.entity_id = $4)) "
    };
}

pub struct Filter {
    pub alert_type: Option<&'static str>,
    pub severity: Option<&'static str>,
    pub resolved: Option<bool>,
    pub product_id: Option<i64>,
}

pub async fn list(
    pool: &PgPool,
    filter: &Filter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Alert>> {
    sqlx::query_as::<_, Alert>(concat!(
        columns!(),
        filtered!(),
        "ORDER BY CASE a.severity WHEN 'critical' THEN 0 WHEN 'warning' THEN 1 ELSE 2 END,
            a.created_at DESC, a.id DESC LIMIT $5 OFFSET $6"
    ))
    .bind(filter.alert_type)
    .bind(filter.severity)
    .bind(filter.resolved)
    .bind(filter.product_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
    .map(|alerts| alerts.into_iter().map(Alert::completed).collect())
}

pub async fn count(pool: &PgPool, filter: &Filter) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!("SELECT COUNT(*) ", filtered!()))
        .bind(filter.alert_type)
        .bind(filter.severity)
        .bind(filter.resolved)
        .bind(filter.product_id)
        .fetch_one(pool)
        .await
}

/// Marks an open alert as resolved; `None` if there is no such open alert.
pub async fn resolve(pool: &PgPool, id: i64) -> sqlx::Result<Option<Alert>> {
    sqlx::query_as(concat!(
        "WITH a AS (
            UPDATE alerts SET resolved_at = now() WHERE id = $1 AND resolved_at IS NULL
                RETURNING *
        ) ",
        columns!(),
        "FROM a"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
    .map(|alert: Option<Alert>| alert.map(Alert::completed))
}

pub async fn exists(pool: &PgPool, id: i64) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM alerts WHERE id = $1)")
        .bind(id)
        .fetch_one(pool)
        .await
}

/// Closes the delay alert of a delivery that is delivered or failed.
pub async fn resolve_ended_delivery(db: impl PgExecutor<'_>, delivery_id: i64) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE alerts SET resolved_at = now()
            WHERE alert_type = 'delivery_delay_risk' AND entity_type = 'delivery'
                AND entity_id = $1 AND resolved_at IS NULL
                AND EXISTS (SELECT 1 FROM deliveries
                    WHERE id = $1 AND status IN ('delivered', 'failed'))",
    )
    .bind(delivery_id)
    .execute(db)
    .await?;
    Ok(())
}

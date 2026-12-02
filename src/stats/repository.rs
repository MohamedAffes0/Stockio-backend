//! SQL queries of the statistics.

use sqlx::PgPool;

use super::{
    dtos::{CurrentState, DailySales, OrderFigures, ProductSales},
    period::Period,
};

/// SQL: the order `o` was placed between the Tunisian days `$1` and `$2`.
macro_rules! in_period {
    () => {
        "o.ordered_at >= $1::date::timestamp AT TIME ZONE 'Africa/Tunis'
            AND o.ordered_at < ($2::date + 1)::timestamp AT TIME ZONE 'Africa/Tunis' "
    };
}

/// SQL: the order `o` counts as a sale.
macro_rules! sold {
    () => {
        "o.status NOT IN ('cancelled', 'returned') "
    };
}

pub async fn order_figures(pool: &PgPool, period: Period) -> sqlx::Result<OrderFigures> {
    sqlx::query_as(concat!(
        "SELECT COUNT(*) AS total,
            COUNT(*) FILTER (WHERE o.status = 'pending') AS pending,
            COUNT(*) FILTER (WHERE o.status = 'confirmed') AS confirmed,
            COUNT(*) FILTER (WHERE o.status = 'shipped') AS shipped,
            COUNT(*) FILTER (WHERE o.status = 'delivered') AS delivered,
            COUNT(*) FILTER (WHERE o.status = 'cancelled') AS cancelled,
            COUNT(*) FILTER (WHERE o.status = 'returned') AS returned,
            COALESCE(SUM(o.total) FILTER (WHERE ",
        sold!(),
        "), 0)::numeric(14,3) AS sales,
            ROUND(AVG(o.total) FILTER (WHERE ",
        sold!(),
        "), 3) AS average_order
            FROM orders o WHERE ",
        in_period!()
    ))
    .bind(period.from)
    .bind(period.to)
    .fetch_one(pool)
    .await
}

pub async fn new_clients(pool: &PgPool, period: Period) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM users
            WHERE role = 'client'
                AND created_at >= $1::date::timestamp AT TIME ZONE 'Africa/Tunis'
                AND created_at < ($2::date + 1)::timestamp AT TIME ZONE 'Africa/Tunis'",
    )
    .bind(period.from)
    .bind(period.to)
    .fetch_one(pool)
    .await
}

pub async fn current_state(pool: &PgPool) -> sqlx::Result<CurrentState> {
    sqlx::query_as(
        "SELECT
            (SELECT COUNT(*) FROM orders WHERE status = 'pending') AS pending_orders,
            (SELECT COUNT(*) FROM orders WHERE status IN ('pending', 'confirmed'))
                AS orders_to_process,
            (SELECT COUNT(*) FROM deliveries WHERE status IN ('assigned', 'in_transit'))
                AS deliveries_in_progress,
            (SELECT COUNT(*) FROM products WHERE is_active AND stock_quantity = 0)
                AS out_of_stock,
            (SELECT COUNT(*) FROM products
                WHERE is_active AND stock_quantity > 0 AND stock_quantity <= reorder_point)
                AS low_stock,
            (SELECT COUNT(*) FROM alerts
                WHERE resolved_at IS NULL AND alert_type IN ('stockout_risk', 'overstock'))
                AS open_stock_alerts,
            (SELECT COUNT(*) FROM alerts
                WHERE resolved_at IS NULL AND alert_type = 'delivery_delay_risk')
                AS open_delay_alerts",
    )
    .fetch_one(pool)
    .await
}

/// One row per day of the period, days without a sale included.
pub async fn daily_sales(pool: &PgPool, period: Period) -> sqlx::Result<Vec<DailySales>> {
    sqlx::query_as(concat!(
        "WITH sales AS (
            SELECT (o.ordered_at AT TIME ZONE 'Africa/Tunis')::date AS day,
                    COUNT(*) AS orders, SUM(o.total) AS sales
                FROM orders o WHERE ",
        in_period!(),
        "AND ",
        sold!(),
        "GROUP BY 1
        )
        SELECT d.day::date AS day, COALESCE(s.orders, 0) AS orders,
                COALESCE(s.sales, 0)::numeric(14,3) AS sales
            FROM generate_series($1::date::timestamp, $2::date::timestamp,
                    interval '1 day') AS d(day)
            LEFT JOIN sales s ON s.day = d.day::date
            ORDER BY d.day"
    ))
    .bind(period.from)
    .bind(period.to)
    .fetch_all(pool)
    .await
}

pub async fn top_products(
    pool: &PgPool,
    period: Period,
    limit: i64,
) -> sqlx::Result<Vec<ProductSales>> {
    sqlx::query_as(concat!(
        "SELECT p.id AS product_id, p.sku, p.name, SUM(i.quantity)::bigint AS units,
                SUM(i.quantity * i.unit_price - i.discount_amount)::numeric(14,3) AS sales
            FROM orders o
            JOIN order_items i ON i.order_id = o.id
            JOIN products p ON p.id = i.product_id
            WHERE ",
        in_period!(),
        "AND ",
        sold!(),
        "GROUP BY p.id ORDER BY sales DESC, p.id LIMIT $3"
    ))
    .bind(period.from)
    .bind(period.to)
    .bind(limit)
    .fetch_all(pool)
    .await
}

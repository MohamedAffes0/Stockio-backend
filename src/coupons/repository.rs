//! SQL queries on the coupons.

use sqlx::PgPool;

use super::{
    dtos::{CouponInput, CouponTab},
    models::{CouponRow, TabCounts},
};

/// SQL: columns of the coupon `c`.
macro_rules! columns {
    () => {
        "SELECT c.id, c.code, c.discount_percent, c.min_order_amount, c.starts_at, c.ends_at,
                c.client_id, now() BETWEEN c.starts_at AND c.ends_at AS is_running,
                CASE WHEN now() < c.starts_at THEN 'scheduled'
                    WHEN now() > c.ends_at THEN 'ended' ELSE 'running' END AS state,
                (SELECT u.full_name FROM users u WHERE u.id = c.client_id) AS client_name,
                (SELECT COUNT(*) FROM orders o
                    WHERE o.coupon_id = c.id AND o.status <> 'cancelled') AS times_used,
                (SELECT MAX(o.ordered_at) FROM orders o
                    WHERE o.coupon_id = c.id AND o.status <> 'cancelled') AS last_used_at "
    };
}

/// SQL: `$1` viewing client (`NULL` for admins, who see everything), `$2` owner,
/// `$3` running only, `$4` tab. A client only sees the coupons
/// still usable, with the rules of `orders::coupons`.
macro_rules! filtered {
    () => {
        "FROM coupons c
            WHERE ($1::bigint IS NULL OR (
                    now() BETWEEN c.starts_at AND c.ends_at
                    AND (c.client_id IS NULL OR c.client_id = $1)
                    AND NOT EXISTS (SELECT 1 FROM orders o
                        WHERE o.coupon_id = c.id AND o.status <> 'cancelled'
                            AND (c.client_id IS NOT NULL OR o.client_id = $1))
                ))
                AND ($2::bigint IS NULL OR c.client_id = $2)
                AND (NOT $3 OR now() BETWEEN c.starts_at AND c.ends_at)
                AND ($4::text IS NULL OR $4 = CASE
                    WHEN now() > c.ends_at THEN 'ended'
                    WHEN now() BETWEEN c.starts_at AND c.ends_at AND $4 = 'running' THEN 'running'
                    WHEN c.client_id IS NULL THEN 'general' ELSE 'personal' END) "
    };
}

pub struct Filter {
    /// `None` for an admin.
    pub viewer: Option<i64>,
    pub client_id: Option<i64>,
    pub running_only: bool,
    pub tab: Option<CouponTab>,
}

pub async fn list(
    pool: &PgPool,
    filter: &Filter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<CouponRow>> {
    sqlx::query_as(concat!(
        columns!(),
        filtered!(),
        "ORDER BY c.starts_at DESC, c.id DESC LIMIT $5 OFFSET $6"
    ))
    .bind(filter.viewer)
    .bind(filter.client_id)
    .bind(filter.running_only)
    .bind(filter.tab.map(CouponTab::as_sql))
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &PgPool, filter: &Filter) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!("SELECT COUNT(*) ", filtered!()))
        .bind(filter.viewer)
        .bind(filter.client_id)
        .bind(filter.running_only)
        .bind(filter.tab.map(CouponTab::as_sql))
        .fetch_one(pool)
        .await
}

/// Coupons per tab: the same rules as the `$4` filter.
pub async fn counts(pool: &PgPool) -> sqlx::Result<TabCounts> {
    sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE now() BETWEEN starts_at AND ends_at) AS running,
                COUNT(*) FILTER (WHERE client_id IS NULL AND now() <= ends_at) AS general,
                COUNT(*) FILTER (WHERE client_id IS NOT NULL AND now() <= ends_at) AS personal,
                COUNT(*) FILTER (WHERE now() > ends_at) AS ended,
                COUNT(*) FILTER (WHERE client_id IS NOT NULL AND now() <= ends_at
                    AND EXISTS (SELECT 1 FROM orders o
                        WHERE o.coupon_id = c.id AND o.status <> 'cancelled')) AS personal_used
            FROM coupons c",
    )
    .fetch_one(pool)
    .await
}

/// `None` if unknown, or not visible to this viewer.
pub async fn find(pool: &PgPool, id: i64, viewer: Option<i64>) -> sqlx::Result<Option<CouponRow>> {
    sqlx::query_as(concat!(columns!(), filtered!(), "AND c.id = $5"))
        .bind(viewer)
        .bind(None::<i64>)
        .bind(false)
        .bind(None::<&str>)
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn insert(pool: &PgPool, input: &CouponInput) -> sqlx::Result<CouponRow> {
    sqlx::query_as(concat!(
        "WITH c AS (
            INSERT INTO coupons (code, discount_percent, min_order_amount, starts_at, ends_at,
                client_id) VALUES ($1, $2, $3, $4, $5, $6) RETURNING *
        ) ",
        columns!(),
        "FROM c"
    ))
    .bind(&input.code)
    .bind(input.discount_percent)
    .bind(input.min_order_amount)
    .bind(input.starts_at)
    .bind(input.ends_at)
    .bind(input.client_id)
    .fetch_one(pool)
    .await
}

/// Returns `None` if the coupon does not exist.
pub async fn update(
    pool: &PgPool,
    id: i64,
    input: &CouponInput,
) -> sqlx::Result<Option<CouponRow>> {
    sqlx::query_as(concat!(
        "WITH c AS (
            UPDATE coupons SET code = $2, discount_percent = $3, min_order_amount = $4,
                starts_at = $5, ends_at = $6, client_id = $7 WHERE id = $1 RETURNING *
        ) ",
        columns!(),
        "FROM c"
    ))
    .bind(id)
    .bind(&input.code)
    .bind(input.discount_percent)
    .bind(input.min_order_amount)
    .bind(input.starts_at)
    .bind(input.ends_at)
    .bind(input.client_id)
    .fetch_optional(pool)
    .await
}

/// Returns `false` if the coupon does not exist. An order refers to it: the
/// foreign key refuses the deletion.
pub async fn delete(pool: &PgPool, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM coupons WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

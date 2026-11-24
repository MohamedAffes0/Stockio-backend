//! SQL queries on the promotions.

use sqlx::PgPool;

use super::{dtos::PromotionInput, models::PromotionRow};

/// SQL: promotion `r` with its product `p`.
macro_rules! columns {
    () => {
        "SELECT r.id, r.product_id, p.name AS product_name, p.unit_price, r.discount_percent,
                r.starts_at, r.ends_at, now() BETWEEN r.starts_at AND r.ends_at AS is_running "
    };
}

/// SQL: `$1` product, `$2` running only, `$3` active products only.
macro_rules! filtered {
    () => {
        "FROM promotions r JOIN products p ON p.id = r.product_id
            WHERE ($1::bigint IS NULL OR r.product_id = $1)
                AND (NOT $2 OR now() BETWEEN r.starts_at AND r.ends_at)
                AND (NOT $3 OR p.is_active) "
    };
}

pub struct Filter {
    pub product_id: Option<i64>,
    /// What non-admins see: running promotions of active products.
    pub public_only: bool,
    pub running_only: bool,
}

pub async fn list(
    pool: &PgPool,
    filter: &Filter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PromotionRow>> {
    sqlx::query_as(concat!(
        columns!(),
        filtered!(),
        "ORDER BY r.starts_at DESC, r.id DESC LIMIT $4 OFFSET $5"
    ))
    .bind(filter.product_id)
    .bind(filter.running_only || filter.public_only)
    .bind(filter.public_only)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &PgPool, filter: &Filter) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!("SELECT COUNT(*) ", filtered!()))
        .bind(filter.product_id)
        .bind(filter.running_only || filter.public_only)
        .bind(filter.public_only)
        .fetch_one(pool)
        .await
}

pub async fn find(pool: &PgPool, id: i64, public_only: bool) -> sqlx::Result<Option<PromotionRow>> {
    sqlx::query_as(concat!(
        columns!(),
        "FROM promotions r JOIN products p ON p.id = r.product_id
            WHERE r.id = $1
                AND (NOT $2 OR (p.is_active AND now() BETWEEN r.starts_at AND r.ends_at))"
    ))
    .bind(id)
    .bind(public_only)
    .fetch_optional(pool)
    .await
}

pub async fn insert(pool: &PgPool, input: &PromotionInput) -> sqlx::Result<PromotionRow> {
    sqlx::query_as(concat!(
        "WITH r AS (
            INSERT INTO promotions (product_id, discount_percent, starts_at, ends_at)
                VALUES ($1, $2, $3, $4) RETURNING *
        ) ",
        columns!(),
        "FROM r JOIN products p ON p.id = r.product_id"
    ))
    .bind(input.product_id)
    .bind(input.discount_percent)
    .bind(input.starts_at)
    .bind(input.ends_at)
    .fetch_one(pool)
    .await
}

/// Returns `None` if the promotion does not exist.
pub async fn update(
    pool: &PgPool,
    id: i64,
    input: &PromotionInput,
) -> sqlx::Result<Option<PromotionRow>> {
    sqlx::query_as(concat!(
        "WITH r AS (
            UPDATE promotions SET product_id = $2, discount_percent = $3, starts_at = $4,
                ends_at = $5 WHERE id = $1 RETURNING *
        ) ",
        columns!(),
        "FROM r JOIN products p ON p.id = r.product_id"
    ))
    .bind(id)
    .bind(input.product_id)
    .bind(input.discount_percent)
    .bind(input.starts_at)
    .bind(input.ends_at)
    .fetch_optional(pool)
    .await
}

/// Returns `false` if the promotion does not exist.
pub async fn delete(pool: &PgPool, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM promotions WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

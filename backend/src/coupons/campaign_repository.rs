//! SQL queries of the coupon campaigns.

use sqlx::PgPool;

use super::{campaign_dtos::ClientContact, dtos::CouponInput, models::CouponRow};

/// Contact of those ids that are still clients.
pub async fn contacts(pool: &PgPool, ids: &[i64]) -> sqlx::Result<Vec<ClientContact>> {
    sqlx::query_as(
        "SELECT u.id AS client_id, u.full_name, u.email,
                EXISTS (SELECT 1 FROM coupons c
                    WHERE c.client_id = u.id AND c.ends_at > now()
                        AND NOT EXISTS (SELECT 1 FROM orders o
                            WHERE o.coupon_id = c.id AND o.status <> 'cancelled')
                ) AS has_open_coupon
            FROM clients cl JOIN users u ON u.id = cl.user_id
            WHERE u.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await
}

/// One statement: either every coupon is created, or none. `template` gives
/// the shared fields, its `code` being the prefix.
pub async fn insert_all(
    pool: &PgPool,
    template: &CouponInput,
    client_ids: &[i64],
) -> sqlx::Result<Vec<CouponRow>> {
    sqlx::query_as(
        "INSERT INTO coupons (code, discount_percent, min_order_amount, starts_at, ends_at,
                client_id)
            SELECT $1 || '-' || id, $2, $3, $4, $5, id FROM unnest($6::bigint[]) AS id
            RETURNING id, code, discount_percent, min_order_amount, starts_at, ends_at,
                client_id, now() BETWEEN starts_at AND ends_at AS is_running,
                0::bigint AS times_used",
    )
    .bind(&template.code)
    .bind(template.discount_percent)
    .bind(template.min_order_amount)
    .bind(template.starts_at)
    .bind(template.ends_at)
    .bind(client_ids)
    .fetch_all(pool)
    .await
}

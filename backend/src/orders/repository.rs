//! SQL queries reading the orders.

use sqlx::PgPool;

use super::models::{Order, OrderItem};

/// An order with its client, its units, its discounts and its payment.
macro_rules! select_order {
    () => {
        "SELECT o.id, o.client_id, u.full_name AS client_name,
                u.email AS client_email,
                (SELECT COALESCE(SUM(i.quantity), 0) FROM order_items i
                    WHERE i.order_id = o.id) AS item_count,
                o.status, o.ordered_at, o.governorate::text AS governorate,
                o.delivery_address, o.delivery_phone,
                o.subtotal, o.discount_total, d.promo_discount,
                o.discount_total - d.promo_discount AS coupon_discount, o.shipping_fee, o.total, c.code AS coupon_code,
                t.method AS payment_method, t.status AS payment_status, t.paid_at
            FROM orders o
            JOIN users u ON u.id = o.client_id
            LEFT JOIN coupons c ON c.id = o.coupon_id
            CROSS JOIN LATERAL (SELECT COALESCE(SUM(discount_amount), 0) AS promo_discount
                FROM order_items WHERE order_id = o.id) d
            LEFT JOIN LATERAL (SELECT method, status, paid_at FROM transactions
                WHERE order_id = o.id ORDER BY id DESC LIMIT 1) t ON TRUE "
    };
}

/// SQL: when `$3` is true, only the order `o` waiting for a carrier.
macro_rules! to_assign {
    () => {
        "($3::bool IS NOT TRUE OR (o.status = 'confirmed'
            AND NOT EXISTS (SELECT 1 FROM deliveries x WHERE x.order_id = o.id))) "
    };
}

/// `owner` restricts to the orders of one client.
pub async fn find(pool: &PgPool, id: i64, owner: Option<i64>) -> sqlx::Result<Option<Order>> {
    sqlx::query_as(concat!(
        select_order!(),
        "WHERE o.id = $1 AND ($2::bigint IS NULL OR o.client_id = $2)"
    ))
    .bind(id)
    .bind(owner)
    .fetch_optional(pool)
    .await
}

/// One page of orders, most recent first.
pub async fn list(
    pool: &PgPool,
    owner: Option<i64>,
    status: Option<&str>,
    to_assign: bool,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Order>> {
    sqlx::query_as(concat!(
        select_order!(),
        "WHERE ($1::bigint IS NULL OR o.client_id = $1) AND ($2::text IS NULL OR o.status = $2)
            AND ",
        to_assign!(),
        "ORDER BY o.ordered_at DESC, o.id DESC LIMIT $4 OFFSET $5"
    ))
    .bind(owner)
    .bind(status)
    .bind(to_assign)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count(
    pool: &PgPool,
    owner: Option<i64>,
    status: Option<&str>,
    to_assign: bool,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!(
        "SELECT COUNT(*) FROM orders o
            WHERE ($1::bigint IS NULL OR o.client_id = $1) AND ($2::text IS NULL OR o.status = $2)
            AND ",
        to_assign!()
    ))
    .bind(owner)
    .bind(status)
    .bind(to_assign)
    .fetch_one(pool)
    .await
}

pub async fn items(pool: &PgPool, order_id: i64) -> sqlx::Result<Vec<OrderItem>> {
    sqlx::query_as(
        // The percentage is not stored: one decimal absorbs the rounding of the
        // discount to the millime.
        "SELECT i.product_id, p.name, p.sku, p.images[1] AS image, i.quantity, i.unit_price,
                i.discount_amount, i.unit_price * i.quantity - i.discount_amount AS line_total,
                ROUND(NULLIF(i.discount_amount, 0) * 100 / NULLIF(i.unit_price * i.quantity, 0), 1)
                    ::numeric(5,2) AS promo_percent
            FROM order_items i JOIN products p ON p.id = i.product_id
            WHERE i.order_id = $1 ORDER BY i.product_id",
    )
    .bind(order_id)
    .fetch_all(pool)
    .await
}

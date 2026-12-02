//! SQL queries on `carts` and `cart_items`.

use sqlx::{PgConnection, PgPool};

use super::models::CartLine;
use crate::orders::pricing::best_promotion;

pub async fn lines(pool: &PgPool, client_id: i64) -> sqlx::Result<Vec<CartLine>> {
    sqlx::query_as(concat!(
        "SELECT p.id AS product_id, p.sku, p.name, p.images[1] AS image, p.unit_price,
                i.quantity, p.stock_quantity, p.is_active, ",
        best_promotion!(),
        " AS promo_percent
            FROM carts c
            JOIN cart_items i ON i.cart_id = c.id
            JOIN products p ON p.id = i.product_id
            WHERE c.client_id = $1
            ORDER BY i.added_at, p.id"
    ))
    .bind(client_id)
    .fetch_all(pool)
    .await
}

/// Stock of a product that can be bought, `None` if unknown or inactive.
pub async fn active_stock(db: &mut PgConnection, product_id: i64) -> sqlx::Result<Option<i32>> {
    sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = $1 AND is_active")
        .bind(product_id)
        .fetch_optional(db)
        .await
}

/// Returns the cart of the client, created if needed, and marks it as updated.
pub async fn open(db: &mut PgConnection, client_id: i64) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "INSERT INTO carts (client_id) VALUES ($1)
            ON CONFLICT (client_id) DO UPDATE SET updated_at = now()
            RETURNING id",
    )
    .bind(client_id)
    .fetch_one(db)
    .await
}

/// Adds the product or replaces its quantity.
pub async fn set_quantity(
    db: &mut PgConnection,
    cart_id: i64,
    product_id: i64,
    quantity: i32,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO cart_items (cart_id, product_id, quantity) VALUES ($1, $2, $3)
            ON CONFLICT (cart_id, product_id) DO UPDATE SET quantity = EXCLUDED.quantity",
    )
    .bind(cart_id)
    .bind(product_id)
    .bind(quantity)
    .execute(db)
    .await?;
    Ok(())
}

/// Returns `false` if the product was not in the cart.
pub async fn remove_item(pool: &PgPool, client_id: i64, product_id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "WITH removed AS (
            DELETE FROM cart_items i USING carts c
                WHERE i.cart_id = c.id AND c.client_id = $1 AND i.product_id = $2
                RETURNING i.cart_id
        )
        UPDATE carts SET updated_at = now() WHERE id IN (SELECT cart_id FROM removed)",
    )
    .bind(client_id)
    .bind(product_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Deletes the cart; its items follow (`ON DELETE CASCADE`).
pub async fn delete(pool: &PgPool, client_id: i64) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM carts WHERE client_id = $1")
        .bind(client_id)
        .execute(pool)
        .await?;
    Ok(())
}

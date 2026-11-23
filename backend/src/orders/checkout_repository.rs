//! SQL used to turn a cart into an order. Every query runs in one transaction.

use sqlx::PgConnection;

use super::{
    delivery::Delivery,
    models::PaymentMethod,
    pricing::{Line, Totals, best_promotion},
};

/// Locks the cart, so that it cannot be ordered twice at the same time.
pub async fn lock_cart(db: &mut PgConnection, client_id: i64) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar("SELECT id FROM carts WHERE client_id = $1 FOR UPDATE")
        .bind(client_id)
        .fetch_optional(db)
        .await
}

/// Content of the cart with the current prices and promotions. The products
/// are locked, always in id order to avoid deadlocks.
pub async fn lock_lines(db: &mut PgConnection, cart_id: i64) -> sqlx::Result<Vec<Line>> {
    sqlx::query_as(concat!(
        "SELECT p.id AS product_id, i.quantity, p.unit_price, p.stock_quantity, p.is_active, ",
        best_promotion!(),
        " AS promo_percent
            FROM cart_items i
            JOIN products p ON p.id = i.product_id
            WHERE i.cart_id = $1
            ORDER BY p.id
            FOR UPDATE OF p"
    ))
    .bind(cart_id)
    .fetch_all(db)
    .await
}

pub async fn profile_governorate(
    db: &mut PgConnection,
    client_id: i64,
) -> sqlx::Result<Option<String>> {
    let governorate: Option<Option<String>> =
        sqlx::query_scalar("SELECT governorate::text FROM clients WHERE user_id = $1")
            .bind(client_id)
            .fetch_optional(db)
            .await?;
    Ok(governorate.flatten())
}

pub async fn account_phone(db: &mut PgConnection, user_id: i64) -> sqlx::Result<Option<String>> {
    let phone: Option<Option<String>> = sqlx::query_scalar("SELECT phone FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(db)
        .await?;
    Ok(phone.flatten())
}

/// Inserts the order and returns its id.
pub async fn insert_order(
    db: &mut PgConnection,
    client_id: i64,
    delivery: &Delivery,
    totals: &Totals,
    coupon_id: Option<i64>,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "INSERT INTO orders (client_id, status, ordered_at, governorate, subtotal,
                discount_total, shipping_fee, total, coupon_id, delivery_address, delivery_phone)
            VALUES ($1, 'pending', now(), $2::governorate, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id",
    )
    .bind(client_id)
    .bind(&delivery.governorate)
    .bind(totals.subtotal)
    .bind(totals.discount_total)
    .bind(totals.shipping_fee)
    .bind(totals.total)
    .bind(coupon_id)
    .bind(&delivery.address)
    .bind(&delivery.phone)
    .fetch_one(db)
    .await
}

/// Records the line and takes its quantity out of the stock.
pub async fn insert_item(db: &mut PgConnection, order_id: i64, line: &Line) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO order_items (order_id, product_id, quantity, unit_price, discount_amount)
            VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(order_id)
    .bind(line.product_id)
    .bind(line.quantity)
    .bind(line.unit_price)
    .bind(line.promo_discount())
    .execute(&mut *db)
    .await?;

    sqlx::query("UPDATE products SET stock_quantity = stock_quantity - $2 WHERE id = $1")
        .bind(line.product_id)
        .bind(line.quantity)
        .execute(db)
        .await?;
    Ok(())
}

/// Records the payment, still `pending`, and removes the cart.
pub async fn finish(
    db: &mut PgConnection,
    order_id: i64,
    method: PaymentMethod,
    totals: &Totals,
    cart_id: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO transactions (order_id, method, status, amount)
            VALUES ($1, $2, 'pending', $3)",
    )
    .bind(order_id)
    .bind(method.as_str())
    .bind(totals.total)
    .execute(&mut *db)
    .await?;

    sqlx::query("DELETE FROM carts WHERE id = $1")
        .bind(cart_id)
        .execute(db)
        .await?;
    Ok(())
}

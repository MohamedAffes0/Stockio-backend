//! SQL of a status change, with its effects on the stock and the payment.

use sqlx::PgConnection;

use super::models::OrderStatus;

/// Current status of the order, locked until the end of the transaction.
pub async fn lock_status(
    db: &mut PgConnection,
    id: i64,
    owner: Option<i64>,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "SELECT status FROM orders
            WHERE id = $1 AND ($2::bigint IS NULL OR client_id = $2) FOR UPDATE",
    )
    .bind(id)
    .bind(owner)
    .fetch_optional(db)
    .await
}

pub async fn has_delivery(db: &mut PgConnection, order_id: i64) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM deliveries WHERE order_id = $1)")
        .bind(order_id)
        .fetch_one(db)
        .await
}

/// Cancellation puts the quantities back in stock (returned goods are not,
/// they may be damaged). Delivery means paid; cancellation and return undo it.
pub async fn apply(db: &mut PgConnection, id: i64, status: OrderStatus) -> sqlx::Result<()> {
    sqlx::query("UPDATE orders SET status = $2 WHERE id = $1")
        .bind(id)
        .bind(status.as_str())
        .execute(&mut *db)
        .await?;

    if status == OrderStatus::Cancelled {
        // Only possible before the departure: the carrier has nothing to do.
        sqlx::query("DELETE FROM deliveries WHERE order_id = $1 AND status = 'assigned'")
            .bind(id)
            .execute(&mut *db)
            .await?;
        sqlx::query(
            "UPDATE products p SET stock_quantity = p.stock_quantity + i.quantity
                FROM order_items i WHERE i.order_id = $1 AND p.id = i.product_id",
        )
        .bind(id)
        .execute(&mut *db)
        .await?;
    }

    let payment = match status {
        OrderStatus::Delivered => {
            "UPDATE transactions SET status = 'paid', paid_at = COALESCE(paid_at, now())
                WHERE order_id = $1 AND status = 'pending'"
        }
        OrderStatus::Cancelled | OrderStatus::Returned => {
            "UPDATE transactions
                SET status = CASE status WHEN 'paid' THEN 'refunded' ELSE 'failed' END
                WHERE order_id = $1 AND status IN ('pending', 'paid')"
        }
        _ => return Ok(()),
    };
    sqlx::query(payment).bind(id).execute(db).await?;
    Ok(())
}

//! SQL queries of the administration of the orders.

use sqlx::PgPool;

use super::dtos::OrderCounts;

pub async fn counts(pool: &PgPool) -> sqlx::Result<OrderCounts> {
    sqlx::query_as(
        "SELECT COUNT(*) AS all,
                COUNT(*) FILTER (WHERE status = 'pending') AS pending,
                COUNT(*) FILTER (WHERE status = 'confirmed') AS confirmed,
                COUNT(*) FILTER (WHERE status = 'shipped') AS shipped,
                COUNT(*) FILTER (WHERE status = 'delivered') AS delivered,
                COUNT(*) FILTER (WHERE status = 'cancelled') AS cancelled,
                COUNT(*) FILTER (WHERE status = 'returned') AS returned
            FROM orders",
    )
    .fetch_one(pool)
    .await
}

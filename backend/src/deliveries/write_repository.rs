//! SQL queries changing the deliveries.

use sqlx::{PgConnection, PgPool};

use super::{
    dtos::Plan,
    models::{DelayReason, DeliveryStatus},
};

/// Returns the id of the new delivery.
pub async fn insert(db: &mut PgConnection, order_id: i64, plan: &Plan) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "INSERT INTO deliveries (order_id, carrier_id, status, promised_at, distance_km)
            VALUES ($1, $2, 'assigned', $3, $4) RETURNING id",
    )
    .bind(order_id)
    .bind(plan.carrier_id)
    .bind(plan.promised_at)
    .bind(plan.distance_km)
    .fetch_one(db)
    .await
}

/// Changes a delivery that has not left yet.
pub async fn replan(pool: &PgPool, id: i64, plan: &Plan) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE deliveries SET carrier_id = $2, promised_at = $3, distance_km = $4
            WHERE id = $1 AND status = 'assigned'",
    )
    .bind(id)
    .bind(plan.carrier_id)
    .bind(plan.promised_at)
    .bind(plan.distance_km)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Order of a delivery, if the carrier (`None`: anyone) is in charge of it.
pub async fn order_of(
    db: &mut PgConnection,
    id: i64,
    carrier_id: Option<i64>,
) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar(
        "SELECT order_id FROM deliveries
            WHERE id = $1 AND ($2::bigint IS NULL OR carrier_id = $2)",
    )
    .bind(id)
    .bind(carrier_id)
    .fetch_optional(db)
    .await
}

pub async fn lock_status(db: &mut PgConnection, id: i64) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT status FROM deliveries WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(db)
        .await
}

/// Records the new status with its date.
pub async fn set_status(
    db: &mut PgConnection,
    id: i64,
    status: DeliveryStatus,
    reason: Option<DelayReason>,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE deliveries SET status = $2, delay_reason = $3,
                shipped_at = CASE WHEN $2 = 'in_transit' THEN now() ELSE shipped_at END,
                delivered_at = CASE WHEN $2 = 'delivered' THEN now() ELSE delivered_at END
            WHERE id = $1",
    )
    .bind(id)
    .bind(status.as_str())
    .bind(reason.map(DelayReason::as_str))
    .execute(db)
    .await?;
    Ok(())
}

/// Returns `false` if this client has no delivered delivery with this id.
pub async fn rate(pool: &PgPool, id: i64, client_id: i64, rating: i16) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE deliveries d SET client_rating = $3 FROM orders o
            WHERE d.id = $1 AND o.id = d.order_id AND o.client_id = $2
                AND d.status = 'delivered'",
    )
    .bind(id)
    .bind(client_id)
    .bind(rating)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

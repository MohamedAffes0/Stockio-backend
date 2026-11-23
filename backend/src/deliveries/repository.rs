//! SQL queries reading the deliveries.

use sqlx::PgPool;

use super::models::Delivery;

/// Restricts to the deliveries of a carrier or of a client's orders.
#[derive(Clone, Copy, Default)]
pub struct Scope {
    pub carrier_id: Option<i64>,
    pub client_id: Option<i64>,
}

#[derive(Default)]
pub struct Filter<'a> {
    pub id: Option<i64>,
    pub order_id: Option<i64>,
    pub status: Option<&'a str>,
}

macro_rules! from_where {
    () => {
        "FROM deliveries d
            JOIN orders o ON o.id = d.order_id
            JOIN users cu ON cu.id = o.client_id
            LEFT JOIN carriers c ON c.user_id = d.carrier_id
            LEFT JOIN users ca ON ca.id = d.carrier_id
            WHERE ($1::bigint IS NULL OR d.carrier_id = $1)
              AND ($2::bigint IS NULL OR o.client_id = $2)
              AND ($3::bigint IS NULL OR d.id = $3)
              AND ($4::bigint IS NULL OR d.order_id = $4)
              AND ($5::text IS NULL OR d.status = $5) "
    };
}

/// One page of deliveries, most recent first.
pub async fn list(
    pool: &PgPool,
    scope: Scope,
    filter: &Filter<'_>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Delivery>> {
    sqlx::query_as(concat!(
        "SELECT d.id, d.order_id, d.carrier_id, c.company_name AS carrier_company,
                ca.phone AS carrier_phone, d.status, d.shipped_at, d.promised_at,
                d.delivered_at, d.distance_km, d.delay_reason, d.client_rating,
                cu.full_name AS client_name, o.governorate::text AS governorate,
                o.delivery_address, o.delivery_phone,
                CASE WHEN EXISTS (SELECT 1 FROM transactions t WHERE t.order_id = o.id
                        AND t.method = 'cash_on_delivery' AND t.status = 'pending')
                    THEN o.total ELSE 0 END AS amount_to_collect ",
        from_where!(),
        "ORDER BY d.id DESC LIMIT $6 OFFSET $7"
    ))
    .bind(scope.carrier_id)
    .bind(scope.client_id)
    .bind(filter.id)
    .bind(filter.order_id)
    .bind(filter.status)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &PgPool, scope: Scope, filter: &Filter<'_>) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!("SELECT COUNT(*) ", from_where!()))
        .bind(scope.carrier_id)
        .bind(scope.client_id)
        .bind(filter.id)
        .bind(filter.order_id)
        .bind(filter.status)
        .fetch_one(pool)
        .await
}

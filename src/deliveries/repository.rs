//! SQL queries reading the deliveries.

use sqlx::PgPool;

use super::{dtos::DeliveryCounts, models::Delivery};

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
    /// `in_progress` or `delivered_today`.
    pub state: Option<&'a str>,
}

/// SQL: the delivery `d` was delivered during the current Tunisian day.
macro_rules! delivered_today {
    () => {
        "d.status = 'delivered' AND d.delivered_at >=
            (now() AT TIME ZONE 'Africa/Tunis')::date::timestamp AT TIME ZONE 'Africa/Tunis' "
    };
}

/// SQL: an open alert says the delivery `d` risks being late.
macro_rules! delay_alert {
    () => {
        "EXISTS (SELECT 1 FROM alerts a WHERE a.alert_type = 'delivery_delay_risk'
            AND a.entity_type = 'delivery' AND a.entity_id = d.id AND a.resolved_at IS NULL) "
    };
}

macro_rules! from_where {
    () => {
        concat!(
            "FROM deliveries d
            JOIN orders o ON o.id = d.order_id
            JOIN users cu ON cu.id = o.client_id
            LEFT JOIN carriers c ON c.user_id = d.carrier_id
            LEFT JOIN users ca ON ca.id = d.carrier_id
            WHERE ($1::bigint IS NULL OR d.carrier_id = $1)
              AND ($2::bigint IS NULL OR o.client_id = $2)
              AND ($3::bigint IS NULL OR d.id = $3)
              AND ($4::bigint IS NULL OR d.order_id = $4)
              AND ($5::text IS NULL OR d.status = $5)
              AND ($6::text IS NULL
                OR ($6 = 'in_progress' AND d.status IN ('assigned', 'in_transit'))
                OR ($6 = 'finished' AND d.status IN ('delivered', 'failed'))
                OR ($6 = 'delivered_today' AND ",
            delivered_today!(),
            ")) "
        )
    };
}

/// One page of deliveries, most recent first; see `DeliveryState` otherwise.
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
                d.delivered_at,
                CASE WHEN d.status IN ('delivered', 'failed')
                    THEN COALESCE(d.delivered_at, d.shipped_at) END AS finished_at,
                d.distance_km, d.delay_reason, d.client_rating,
                $1::bigint IS NULL AND $2::bigint IS NULL AND ",
        delay_alert!(),
        "AS delay_alert,
                cu.full_name AS client_name, o.governorate::text AS governorate,
                o.delivery_address, o.delivery_phone,
                CASE WHEN EXISTS (SELECT 1 FROM transactions t WHERE t.order_id = o.id
                        AND t.method = 'cash_on_delivery' AND t.status = 'pending')
                    THEN o.total ELSE 0 END AS amount_to_collect,
                o.total AS order_total,
                (SELECT t.method FROM transactions t WHERE t.order_id = o.id
                    ORDER BY t.id DESC LIMIT 1) AS payment_method ",
        from_where!(),
        "ORDER BY CASE WHEN $6 = 'in_progress' THEN NOT ",
        delay_alert!(),
        "END, CASE WHEN $6 = 'in_progress' THEN d.promised_at END,
            CASE WHEN $6 = 'finished' THEN COALESCE(d.delivered_at, d.shipped_at) END
                DESC NULLS LAST,
            d.id DESC LIMIT $7 OFFSET $8"
    ))
    .bind(scope.carrier_id)
    .bind(scope.client_id)
    .bind(filter.id)
    .bind(filter.order_id)
    .bind(filter.status)
    .bind(filter.state)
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
        .bind(filter.state)
        .fetch_one(pool)
        .await
}

/// `in_progress` follows `deliveries_in_progress` of `stats`, shown in the
/// menu: keep both in step.
pub async fn counts(pool: &PgPool) -> sqlx::Result<DeliveryCounts> {
    sqlx::query_as(concat!(
        "SELECT COUNT(*) FILTER (WHERE d.status IN ('assigned', 'in_transit')) AS in_progress,
                (SELECT COUNT(*) FROM orders o WHERE o.status = 'confirmed'
                    AND NOT EXISTS (SELECT 1 FROM deliveries x WHERE x.order_id = o.id))
                    AS to_assign,
                COUNT(*) FILTER (WHERE ",
        delivered_today!(),
        ") AS delivered_today,
                COUNT(*) FILTER (WHERE d.status = 'failed') AS failed
            FROM deliveries d"
    ))
    .fetch_one(pool)
    .await
}

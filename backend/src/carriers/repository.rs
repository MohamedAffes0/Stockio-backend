//! SQL queries on the carriers.

use sqlx::PgPool;

use super::dtos::Carrier;
use crate::users::models::VehicleType;

macro_rules! select_carrier {
    () => {
        "SELECT c.user_id, u.full_name, u.email, u.phone, c.company_name, c.vehicle_type,
                c.zone::text AS zone,
                (SELECT COUNT(*) FROM deliveries d WHERE d.carrier_id = c.user_id
                    AND d.status IN ('assigned', 'in_transit')) AS deliveries_in_progress
            FROM carriers c JOIN users u ON u.id = c.user_id "
    };
}

pub async fn list(pool: &PgPool, zone: Option<&str>) -> sqlx::Result<Vec<Carrier>> {
    sqlx::query_as(concat!(
        select_carrier!(),
        "WHERE $1::text IS NULL OR c.zone::text = $1 ORDER BY c.user_id"
    ))
    .bind(zone)
    .fetch_all(pool)
    .await
}

pub async fn find(pool: &PgPool, id: i64) -> sqlx::Result<Option<Carrier>> {
    sqlx::query_as(concat!(select_carrier!(), "WHERE c.user_id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Returns `false` if the carrier does not exist.
pub async fn update(
    pool: &PgPool,
    id: i64,
    company_name: &str,
    vehicle_type: VehicleType,
    zone: Option<&str>,
) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE carriers SET company_name = $2, vehicle_type = $3, zone = $4::governorate
            WHERE user_id = $1",
    )
    .bind(id)
    .bind(company_name)
    .bind(vehicle_type.as_str())
    .bind(zone)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

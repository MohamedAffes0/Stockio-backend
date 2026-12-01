//! SQL queries on the carriers.

use sqlx::PgPool;

use super::dtos::{Carrier, CarrierCounts};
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

/// The carriers of a zone and a vehicle whose name, company or zone matches
/// the `ILIKE` pattern.
pub async fn list(
    pool: &PgPool,
    zone: Option<&str>,
    vehicle: Option<VehicleType>,
    pattern: Option<&str>,
) -> sqlx::Result<Vec<Carrier>> {
    sqlx::query_as(concat!(
        select_carrier!(),
        "WHERE ($1::text IS NULL OR c.zone::text = $1)
            AND ($2::text IS NULL OR c.vehicle_type = $2)
            AND ($3::text IS NULL OR u.full_name ILIKE $3 OR c.company_name ILIKE $3
                OR c.zone::text ILIKE $3)
            ORDER BY c.user_id"
    ))
    .bind(zone)
    .bind(vehicle.map(VehicleType::as_str))
    .bind(pattern)
    .fetch_all(pool)
    .await
}

pub async fn counts(pool: &PgPool) -> sqlx::Result<CarrierCounts> {
    sqlx::query_as(
        "SELECT COUNT(*) AS all,
                COUNT(*) FILTER (WHERE vehicle_type = 'moto') AS moto,
                COUNT(*) FILTER (WHERE vehicle_type = 'voiture') AS voiture,
                COUNT(*) FILTER (WHERE vehicle_type = 'camionnette') AS camionnette,
                COUNT(*) FILTER (WHERE vehicle_type = 'camion') AS camion
            FROM carriers",
    )
    .fetch_one(pool)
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

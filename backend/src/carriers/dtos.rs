//! Request and response bodies of the carrier routes.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::users::models::VehicleType;

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Carrier {
    pub user_id: i64,
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub company_name: String,
    /// `moto`, `voiture`, `camionnette` or `camion`.
    pub vehicle_type: String,
    /// Governorate where the carrier works.
    pub zone: Option<String>,
    /// Deliveries assigned or in transit.
    pub deliveries_in_progress: i64,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct UpdateCarrierRequest {
    pub company_name: String,
    pub vehicle_type: VehicleType,
    /// Omit or send `null` to remove the zone.
    pub zone: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListCarriersQuery {
    /// Only the carriers of this governorate.
    pub zone: Option<String>,
    /// Only the carriers with this vehicle: `moto`, `voiture`, `camionnette` or `camion`.
    pub vehicle_type: Option<VehicleType>,
    /// Part of the name, the company or the zone.
    pub q: Option<String>,
}

/// Carriers per vehicle, beside the tabs of the list.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CarrierCounts {
    pub all: i64,
    pub moto: i64,
    pub voiture: i64,
    pub camionnette: i64,
    pub camion: i64,
}

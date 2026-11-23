//! Request and response bodies of the carrier routes.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};

use crate::users::models::VehicleType;

#[derive(Serialize, FromRow, ToSchema)]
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
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateCarrierRequest {
    pub company_name: String,
    pub vehicle_type: VehicleType,
    /// Omit or send `null` to remove the zone.
    pub zone: Option<String>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListCarriersQuery {
    /// Only the carriers of this governorate.
    pub zone: Option<String>,
}

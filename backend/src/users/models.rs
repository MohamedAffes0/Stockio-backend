//! Data stored in the `users`, `clients` and `carriers` tables.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Values of the `users.role` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Client,
    Carrier,
}

impl Role {
    /// Value stored in the `users.role` column.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Client => "client",
            Self::Carrier => "carrier",
        }
    }
}

impl TryFrom<String> for Role {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "admin" => Ok(Self::Admin),
            "client" => Ok(Self::Client),
            "carrier" => Ok(Self::Carrier),
            other => Err(format!("unknown role: {other}")),
        }
    }
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct UserProfile {
    pub id: i64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    #[sqlx(try_from = "String")]
    pub role: Role,
    pub is_active: bool,
}

/// A user as returned by the admin list (includes optional carrier details).
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct AdminUserRow {
    pub id: i64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    #[sqlx(try_from = "String")]
    pub role: Role,
    pub is_active: bool,
    /// Only set for carriers.
    pub company_name: Option<String>,
    /// `moto`, `voiture`, `camionnette` or `camion`; only set for carriers.
    pub vehicle_type: Option<String>,
    /// Only set for carriers.
    pub zone: Option<String>,
}

/// Values of the `carriers.vehicle_type` column.
#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
pub enum VehicleType {
    Moto,
    Voiture,
    Camionnette,
    Camion,
}

impl VehicleType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Moto => "moto",
            Self::Voiture => "voiture",
            Self::Camionnette => "camionnette",
            Self::Camion => "camion",
        }
    }
}

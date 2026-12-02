//! Request and response bodies of the user routes.

use serde::{Deserialize, Serialize};

use sqlx::FromRow;

use super::models::{AdminUserRow, Role, VehicleType};

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListUsersQuery {
    /// Filter by name or email (case-insensitive substring).
    pub q: Option<String>,
    /// Only return the users who have this role.
    pub role: Option<Role>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of users to skip.
    pub offset: Option<i64>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct UserList {
    pub items: Vec<AdminUserRow>,
    /// Number of users matching the filter, all pages included.
    pub total: i64,
}

/// Per-role counts of all accounts (no filter applied).
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct UserCounts {
    pub all: i64,
    pub clients: i64,
    pub carriers: i64,
    pub admins: i64,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CarrierDetails {
    pub company_name: String,
    pub vehicle_type: VehicleType,
    /// Governorate name, for example `Tunis` or `Gabès`.
    pub zone: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CreateUserRequest {
    pub email: String,
    pub password: String,
    pub role: Role,
    pub full_name: String,
    pub phone: Option<String>,
    /// Required when `role` is `carrier`, forbidden otherwise.
    pub carrier: Option<CarrierDetails>,
}

/// The role cannot be changed.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct UpdateUserRequest {
    pub email: String,
    pub full_name: String,
    /// Omit or send `null` to remove the phone number.
    pub phone: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ChangePasswordRequest {
    /// Required to change your own password.
    pub current_password: Option<String>,
    pub new_password: String,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SetActiveRequest {
    pub active: bool,
}

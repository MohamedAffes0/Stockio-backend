//! Request and response bodies of the user routes.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::models::{Role, UserProfile, VehicleType};

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListUsersQuery {
    /// Only return the users who have this role.
    pub role: Option<Role>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of users to skip.
    pub offset: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct UserList {
    pub items: Vec<UserProfile>,
    /// Number of users matching the filter, all pages included.
    pub total: i64,
}

#[derive(Deserialize, ToSchema)]
pub struct CarrierDetails {
    pub company_name: String,
    pub vehicle_type: VehicleType,
    /// Governorate name, for example `Tunis` or `Gabès`.
    pub zone: Option<String>,
}

#[derive(Deserialize, ToSchema)]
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
#[derive(Deserialize, ToSchema)]
pub struct UpdateUserRequest {
    pub email: String,
    pub full_name: String,
    /// Omit or send `null` to remove the phone number.
    pub phone: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    /// Required to change your own password.
    pub current_password: Option<String>,
    pub new_password: String,
}

//! Changes to an existing account: profile, password and deletion.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{ChangePasswordRequest, SetActiveRequest, UpdateUserRequest},
    models::{Role, UserProfile},
    repository,
    validation::{hash_new_password, required, valid_email},
};
use crate::{
    auth::{
        extractor::{AuthenticatedUser, require_self_or_admin},
        password,
    },
    errors::{database_error, internal_error},
};

/// `PUT /users/{id}`: replaces email, name and phone (admin or owner).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/users/{id}",
        tag = "Users",
        params(("id" = i64, Path, description = "User id")),
        request_body = UpdateUserRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Updated profile", body = UserProfile),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Another user's account"),
            (status = 404, description = "Unknown user"),
            (status = 409, description = "Email already used"),
            (status = 422, description = "Invalid or missing field"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_user(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<UpdateUserRequest>,
) -> Result<Json<UserProfile>, StatusCode> {
    require_self_or_admin(&user, id)?;

    let email = valid_email(&request.email)?;
    let full_name = required(&request.full_name)?;
    repository::update(&pool, id, email, full_name, request.phone.as_deref())
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// `PUT /users/{id}/password`: changes a password (admin or owner).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/users/{id}/password",
        tag = "Users",
        params(("id" = i64, Path, description = "User id")),
        request_body = ChangePasswordRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Password changed"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Another user's account, or wrong current password"),
            (status = 404, description = "Unknown user"),
            (status = 422, description = "New password shorter than 8 characters"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn change_password(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<StatusCode, StatusCode> {
    require_self_or_admin(&user, id)?;

    // An admin resets someone else's password without knowing the current one.
    if user.user_id == id {
        let stored = repository::find_password_hash(&pool, id)
            .await
            .map_err(database_error)?
            .ok_or(StatusCode::NOT_FOUND)?;
        let current = request.current_password.ok_or(StatusCode::FORBIDDEN)?;
        let valid = tokio::task::spawn_blocking(move || password::verify(&current, &stored))
            .await
            .map_err(internal_error)?;
        if !valid {
            return Err(StatusCode::FORBIDDEN);
        }
    }

    let hash = hash_new_password(request.new_password).await?;
    let updated = repository::set_password_hash(&pool, id, &hash)
        .await
        .map_err(database_error)?;
    if !updated {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /users/{id}/active`: activates or deactivates an account (admin, not own).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/users/{id}/active",
        tag = "Users",
        params(("id" = i64, Path, description = "User id")),
        request_body = SetActiveRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Status updated"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin, or own account"),
            (status = 404, description = "Unknown user"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn set_active(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<SetActiveRequest>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;
    if user.user_id == id {
        return Err(StatusCode::FORBIDDEN);
    }
    let updated = repository::set_active(&pool, id, request.active)
        .await
        .map_err(database_error)?;
    if !updated {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /users/{id}`: deletes an account (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/users/{id}",
        tag = "Users",
        params(("id" = i64, Path, description = "User id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown user"),
            (status = 409, description = "Own account, or user with orders or deliveries"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_user(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;
    // So that an admin cannot remove the last admin account.
    if user.user_id == id {
        return Err(StatusCode::CONFLICT);
    }

    let deleted = repository::delete(&pool, id)
        .await
        .map_err(database_error)?;
    if !deleted {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

//! `/clients/me`: the logged-in client reads and completes their profile.

use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;
use sqlx::PgPool;

use super::{dtos::ClientProfile, repository};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// Rejects the values that the database would refuse or that make no sense.
fn validate(profile: &ClientProfile) -> Result<(), StatusCode> {
    let household_ok = profile
        .household_size
        .is_none_or(|size| (1..=20).contains(&size));
    let birth_date_ok = profile
        .birth_date
        .is_none_or(|date| date <= Utc::now().date_naive());
    if household_ok && birth_date_ok {
        Ok(())
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    }
}

/// An interest pointing to a missing category is an invalid field.
fn interest_error(error: sqlx::Error) -> StatusCode {
    match error.as_database_error() {
        Some(e) if e.is_foreign_key_violation() => StatusCode::UNPROCESSABLE_ENTITY,
        _ => database_error(error),
    }
}

async fn load_profile(pool: &PgPool, user_id: i64) -> Result<Json<ClientProfile>, StatusCode> {
    repository::find(pool, user_id)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// `GET /clients/me`: profile of the logged-in client.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/clients/me",
        tag = "Clients",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Client profile", body = ClientProfile),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 404, description = "Account no longer exists"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_profile(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<ClientProfile>, StatusCode> {
    user.require(Role::Client)?;
    load_profile(&pool, user.user_id).await
}

/// `PUT /clients/me`: replaces the whole profile; omitted fields are emptied.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/clients/me",
        tag = "Clients",
        request_body = ClientProfile,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved profile", body = ClientProfile),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 404, description = "Account no longer exists"),
            (status = 422, description = "Invalid value or unknown category"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_profile(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(mut profile): Json<ClientProfile>,
) -> Result<Json<ClientProfile>, StatusCode> {
    user.require(Role::Client)?;
    validate(&profile)?;
    profile.interests.sort_unstable();
    profile.interests.dedup();

    let mut tx = pool.begin().await.map_err(database_error)?;
    let found = repository::update(&mut tx, user.user_id, &profile)
        .await
        .map_err(database_error)?;
    if !found {
        return Err(StatusCode::NOT_FOUND);
    }
    repository::replace_interests(&mut tx, user.user_id, &profile.interests)
        .await
        .map_err(interest_error)?;
    tx.commit().await.map_err(database_error)?;

    load_profile(&pool, user.user_id).await
}

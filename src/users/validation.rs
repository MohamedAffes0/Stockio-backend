//! Checks applied to the fields sent by clients.

use axum::http::StatusCode;

use crate::{auth::password, errors::internal_error};

const MIN_PASSWORD_LENGTH: usize = 8;

/// Trims the value and rejects it if nothing is left.
pub fn required(value: &str) -> Result<&str, StatusCode> {
    Some(value.trim())
        .filter(|v| !v.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

pub fn valid_email(value: &str) -> Result<&str, StatusCode> {
    let email = required(value)?;
    match email.split_once('@') {
        Some((local, domain)) if !local.is_empty() && !domain.is_empty() => Ok(email),
        _ => Err(StatusCode::UNPROCESSABLE_ENTITY),
    }
}

/// Checks the length of a new password, then hashes it.
pub async fn hash_new_password(new_password: String) -> Result<String, StatusCode> {
    if new_password.chars().count() < MIN_PASSWORD_LENGTH {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    // Argon2 is CPU-heavy: keep it off the async threads.
    tokio::task::spawn_blocking(move || password::hash(&new_password))
        .await
        .map_err(internal_error)?
        .map_err(internal_error)
}

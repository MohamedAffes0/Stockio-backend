//! Maps internal failures to HTTP statuses.

use axum::http::StatusCode;

/// Logs the error and hides its details from the client.
pub fn internal_error(error: impl std::fmt::Display) -> StatusCode {
    tracing::error!(%error, "internal error");
    StatusCode::INTERNAL_SERVER_ERROR
}

/// Turns the errors caused by the request into client error statuses.
pub fn database_error(error: sqlx::Error) -> StatusCode {
    match error.as_database_error() {
        // Email already used, or user still referenced by orders or deliveries.
        Some(e) if e.is_unique_violation() || e.is_foreign_key_violation() => StatusCode::CONFLICT,
        // 22P02: unknown value for the `governorate` enum.
        Some(e) if e.code().as_deref() == Some("22P02") => StatusCode::UNPROCESSABLE_ENTITY,
        _ => internal_error(error),
    }
}

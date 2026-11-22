use axum::{extract::State, http::StatusCode};
use sqlx::PgPool;

/// Checks that the server responds and the database is reachable.
pub async fn health(State(pool): State<PgPool>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => StatusCode::OK,
        Err(error) => {
            tracing::error!(%error, "database unreachable");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

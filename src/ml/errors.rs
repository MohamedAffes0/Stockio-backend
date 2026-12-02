//! Statuses for admin actions, where an ML failure must not be hidden.

use axum::http::StatusCode;

/// `409` when a job is already running; any other failure is `503`.
pub fn job_error(error: reqwest::Error) -> StatusCode {
    tracing::warn!(%error, "ML request failed");
    status_for(error.status())
}

fn status_for(ml_status: Option<StatusCode>) -> StatusCode {
    match ml_status {
        Some(StatusCode::CONFLICT) => StatusCode::CONFLICT,
        // Unreachable, no model (404 over there) or internal failure.
        _ => StatusCode::SERVICE_UNAVAILABLE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_running_job_keeps_its_status() {
        assert_eq!(status_for(Some(StatusCode::CONFLICT)), StatusCode::CONFLICT);
        for other in [
            None,
            Some(StatusCode::NOT_FOUND),
            Some(StatusCode::BAD_GATEWAY),
        ] {
            assert_eq!(status_for(other), StatusCode::SERVICE_UNAVAILABLE);
        }
    }
}

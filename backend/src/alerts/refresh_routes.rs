//! `POST /alerts/refresh` (admin): asks the ML service for new stock alerts.

use axum::{extract::State, http::StatusCode};

use crate::{
    auth::extractor::AuthenticatedUser,
    ml::{client::MlClient, errors::job_error},
    users::models::Role,
};

/// `POST /alerts/refresh`: recomputes the stock alerts from the stored
/// forecasts, in the background (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/alerts/refresh",
        tag = "Alerts",
        security(("bearer_auth" = [])),
        responses(
            (status = 202, description = "Job started"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "A forecast job is already running"),
            (status = 503, description = "ML service unavailable")
        )
    )
)]
pub async fn refresh_alerts(
    State(ml): State<MlClient>,
    user: AuthenticatedUser,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;
    ml.start("/forecast/alerts").await.map_err(job_error)?;
    Ok(StatusCode::ACCEPTED)
}

//! `POST /forecasts/refresh` and `GET /forecasts/status` (admin): the ML
//! service computes the forecasts in the background.

use axum::{Json, extract::State, http::StatusCode};

use super::dtos::{ForecastJobStatus, MlForecastStatus};
use crate::{
    auth::extractor::AuthenticatedUser,
    ml::{client::MlClient, errors::job_error},
    users::models::Role,
};

/// `POST /forecasts/refresh`: new forecasts with the current model, then new
/// alerts (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/forecasts/refresh",
        tag = "Forecasts",
        security(("bearer_auth" = [])),
        responses(
            (status = 202, description = "Job started, follow it with /forecasts/status"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "A job is already running"),
            (status = 503, description = "ML service unavailable or without model")
        )
    )
)]
pub async fn refresh_forecasts(
    State(ml): State<MlClient>,
    user: AuthenticatedUser,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;
    ml.start("/forecast/refresh").await.map_err(job_error)?;
    Ok(StatusCode::ACCEPTED)
}

/// `GET /forecasts/status`: is a job running, and up to which day do the
/// forecasts go (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/forecasts/status",
        tag = "Forecasts",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Job status", body = ForecastJobStatus),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 503, description = "ML service unavailable")
        )
    )
)]
pub async fn forecast_status(
    State(ml): State<MlClient>,
    user: AuthenticatedUser,
) -> Result<Json<ForecastJobStatus>, StatusCode> {
    user.require(Role::Admin)?;
    let status: MlForecastStatus = ml.get("/forecast/status").await.map_err(job_error)?;
    Ok(Json(status.into()))
}

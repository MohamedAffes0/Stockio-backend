//! `GET /alerts` and `PUT /alerts/{id}/resolve` (admin).

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Alert, AlertList, AlertType, ListAlertsQuery, Severity},
    repository::{self, Filter},
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

/// `GET /alerts`: open alerts by default (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/alerts",
        tag = "Alerts",
        params(ListAlertsQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Alerts", body = AlertList),
            (status = 400, description = "Unknown type, severity or status"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_alerts(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListAlertsQuery>,
) -> Result<Json<AlertList>, StatusCode> {
    user.require(Role::Admin)?;
    let filter = Filter {
        alert_type: query.alert_type.map(AlertType::as_str),
        severity: query.severity.map(Severity::as_str),
        resolved: query.status.unwrap_or_default().resolved(),
        product_id: query.product_id,
    };
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let items = repository::list(&pool, &filter, limit, offset)
        .await
        .map_err(database_error)?;
    let total = repository::count(&pool, &filter)
        .await
        .map_err(database_error)?;
    Ok(Json(AlertList { items, total }))
}

/// `PUT /alerts/{id}/resolve`: closes an alert. The ML service opens a new one
/// if the cause is still there at its next run (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/alerts/{id}/resolve",
        tag = "Alerts",
        params(("id" = i64, Path, description = "Alert id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Resolved alert", body = Alert),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown alert"),
            (status = 409, description = "Already resolved"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn resolve_alert(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<Alert>, StatusCode> {
    user.require(Role::Admin)?;

    if let Some(alert) = repository::resolve(&pool, id)
        .await
        .map_err(database_error)?
    {
        return Ok(Json(alert));
    }
    let known = repository::exists(&pool, id)
        .await
        .map_err(database_error)?;
    Err(if known {
        StatusCode::CONFLICT
    } else {
        StatusCode::NOT_FOUND
    })
}

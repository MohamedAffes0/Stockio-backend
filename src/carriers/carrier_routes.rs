//! `/carriers`: listing (admin), reading and updating (admin or the carrier).

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Carrier, CarrierCounts, ListCarriersQuery, UpdateCarrierRequest},
    repository,
};
use crate::{
    auth::extractor::{AuthenticatedUser, require_self_or_admin},
    errors::database_error,
    products::product_routes::search_pattern,
    users::{models::Role, validation::required},
};

async fn load(pool: &PgPool, id: i64) -> Result<Json<Carrier>, StatusCode> {
    repository::find(pool, id)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// `GET /carriers`: all the carriers (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/carriers",
        tag = "Carriers",
        params(ListCarriersQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Carriers ordered by id", body = [Carrier]),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_carriers(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListCarriersQuery>,
) -> Result<Json<Vec<Carrier>>, StatusCode> {
    user.require(Role::Admin)?;
    let pattern = search_pattern(query.q.as_deref());
    repository::list(
        &pool,
        query.zone.as_deref(),
        query.vehicle_type,
        pattern.as_deref(),
    )
    .await
    .map(Json)
    .map_err(database_error)
}

/// `GET /carriers/counts`: carriers per vehicle (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/carriers/counts",
        tag = "Carriers",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Counts", body = CarrierCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_carriers(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<CarrierCounts>, StatusCode> {
    user.require(Role::Admin)?;
    repository::counts(&pool)
        .await
        .map(Json)
        .map_err(database_error)
}

/// `GET /carriers/{id}`: one carrier (admin or the carrier).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/carriers/{id}",
        tag = "Carriers",
        params(("id" = i64, Path, description = "User id of the carrier")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Carrier", body = Carrier),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Another account"),
            (status = 404, description = "Unknown carrier"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_carrier(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<Carrier>, StatusCode> {
    require_self_or_admin(&user, id)?;
    load(&pool, id).await
}

/// `PUT /carriers/{id}`: company, vehicle and zone (admin or the carrier).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/carriers/{id}",
        tag = "Carriers",
        params(("id" = i64, Path, description = "User id of the carrier")),
        request_body = UpdateCarrierRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved carrier", body = Carrier),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Another account"),
            (status = 404, description = "Unknown carrier"),
            (status = 422, description = "Invalid value or unknown governorate"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_carrier(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<UpdateCarrierRequest>,
) -> Result<Json<Carrier>, StatusCode> {
    require_self_or_admin(&user, id)?;
    let company_name = required(&request.company_name)?;

    let found = repository::update(
        &pool,
        id,
        company_name,
        request.vehicle_type,
        request.zone.as_deref(),
    )
    .await
    .map_err(database_error)?;
    if !found {
        return Err(StatusCode::NOT_FOUND);
    }
    load(&pool, id).await
}

//! `GET /deliveries[/{id}]`: all (admin), assigned to the carrier, or of the
//! client's orders.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{DeliveryList, ListDeliveriesQuery},
    models::{Delivery, DeliveryState, DeliveryStatus},
    repository::{self, Filter, Scope},
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

fn scope(user: &AuthenticatedUser) -> Scope {
    match user.role {
        Role::Admin => Scope::default(),
        Role::Carrier => Scope {
            carrier_id: Some(user.user_id),
            ..Scope::default()
        },
        Role::Client => Scope {
            client_id: Some(user.user_id),
            ..Scope::default()
        },
    }
}

/// `404` also for a delivery that this user may not see.
pub async fn load(pool: &PgPool, id: i64, scope: Scope) -> Result<Json<Delivery>, StatusCode> {
    let filter = Filter {
        id: Some(id),
        ..Filter::default()
    };
    repository::list(pool, scope, &filter, 1, 0)
        .await
        .map_err(database_error)?
        .pop()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// `GET /deliveries`: most recent first.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/deliveries",
        tag = "Deliveries",
        params(ListDeliveriesQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Deliveries", body = DeliveryList),
            (status = 401, description = "Missing or invalid access token"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_deliveries(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListDeliveriesQuery>,
) -> Result<Json<DeliveryList>, StatusCode> {
    let scope = scope(&user);
    let filter = Filter {
        id: None,
        order_id: query.order_id,
        status: query.status.map(DeliveryStatus::as_str),
        state: query.state.map(DeliveryState::as_str),
    };
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let items = repository::list(&pool, scope, &filter, limit, offset)
        .await
        .map_err(database_error)?;
    let total = repository::count(&pool, scope, &filter)
        .await
        .map_err(database_error)?;
    Ok(Json(DeliveryList { items, total }))
}

/// `GET /deliveries/{id}`: one delivery.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/deliveries/{id}",
        tag = "Deliveries",
        params(("id" = i64, Path, description = "Delivery id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Delivery", body = Delivery),
            (status = 401, description = "Missing or invalid access token"),
            (status = 404, description = "Unknown delivery"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_delivery(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<Delivery>, StatusCode> {
    load(&pool, id, scope(&user)).await
}

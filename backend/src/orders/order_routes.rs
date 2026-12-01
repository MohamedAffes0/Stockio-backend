//! `GET /orders` and `GET /orders/{id}`: own orders, or all of them for admins.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{ListOrdersQuery, OrderDetails, OrderList},
    models::OrderStatus,
    repository,
};
use crate::{
    auth::extractor::AuthenticatedUser,
    deliveries::repository::{self as deliveries, Filter, Scope},
    errors::database_error,
    users::models::Role,
};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

/// Client whose orders are visible: `None` for admins, who see everything.
pub fn owner(user: &AuthenticatedUser) -> Result<Option<i64>, StatusCode> {
    match user.role {
        Role::Admin => Ok(None),
        Role::Client => Ok(Some(user.user_id)),
        Role::Carrier => Err(StatusCode::FORBIDDEN),
    }
}

/// `404` also for the order of another client, not to reveal that it exists.
pub async fn load_order(
    pool: &PgPool,
    id: i64,
    owner: Option<i64>,
) -> Result<OrderDetails, StatusCode> {
    let order = repository::find(pool, id, owner)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let items = repository::items(pool, id).await.map_err(database_error)?;
    let scope = Scope {
        client_id: owner,
        ..Scope::default()
    };
    let filter = Filter {
        order_id: Some(id),
        ..Filter::default()
    };
    let delivery = deliveries::list(pool, scope, &filter, 1, 0)
        .await
        .map_err(database_error)?
        .pop();
    Ok(OrderDetails {
        order,
        items,
        delivery,
    })
}

/// `GET /orders`: most recent first.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/orders",
        tag = "Orders",
        params(ListOrdersQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Orders", body = OrderList),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Carrier account"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_orders(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListOrdersQuery>,
) -> Result<Json<OrderList>, StatusCode> {
    let owner = owner(&user)?;
    let status = query.status.map(OrderStatus::as_str);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let to_assign = query.to_assign.unwrap_or(false);

    let items = repository::list(&pool, owner, status, to_assign, limit, offset)
        .await
        .map_err(database_error)?;
    let total = repository::count(&pool, owner, status, to_assign)
        .await
        .map_err(database_error)?;
    Ok(Json(OrderList { items, total }))
}

/// `GET /orders/{id}`: one order with its items and its delivery.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/orders/{id}",
        tag = "Orders",
        params(("id" = i64, Path, description = "Order id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Order", body = OrderDetails),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Carrier account"),
            (status = 404, description = "Unknown order"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_order(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<OrderDetails>, StatusCode> {
    load_order(&pool, id, owner(&user)?).await.map(Json)
}

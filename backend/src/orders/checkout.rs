//! `POST /orders`: turns the cart of the client into an order.

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{
    checkout_repository as sql, coupons, delivery,
    dtos::{CreateOrderRequest, OrderDetails},
    order_routes::load_order,
    pricing,
    shipping::ShippingRules,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `POST /orders`: everything is done in one transaction, or nothing.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/orders",
        tag = "Orders",
        request_body = CreateOrderRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created order", body = OrderDetails),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 409, description = "Empty cart, or a product is no longer available"),
            (status = 422, description = "Invalid delivery data, or coupon not usable"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_order(
    State(pool): State<PgPool>,
    State(shipping): State<ShippingRules>,
    user: AuthenticatedUser,
    Json(request): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderDetails>), StatusCode> {
    user.require(Role::Client)?;
    let client_id = user.user_id;
    let mut tx = pool.begin().await.map_err(database_error)?;

    let cart_id = sql::lock_cart(&mut tx, client_id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::CONFLICT)?;
    let lines = sql::lock_lines(&mut tx, cart_id)
        .await
        .map_err(database_error)?;
    let available = |l: &pricing::Line| l.is_active && l.stock_quantity >= l.quantity;
    if lines.is_empty() || !lines.iter().all(available) {
        return Err(StatusCode::CONFLICT);
    }

    let delivery = delivery::resolve(&mut tx, client_id, &request).await?;

    let coupon = match request.coupon_code.as_deref() {
        Some(code) => {
            let amount = pricing::after_promotions(&lines);
            Some(coupons::check(&mut tx, code, client_id, amount).await?)
        }
        None => None,
    };
    let percent = coupon.as_ref().map(|c| c.discount_percent);
    let totals = pricing::totals(&lines, percent, &shipping);

    let coupon_id = coupon.map(|c| c.id);
    let order_id = sql::insert_order(&mut tx, client_id, &delivery, &totals, coupon_id)
        .await
        .map_err(database_error)?;
    for line in &lines {
        sql::insert_item(&mut tx, order_id, line)
            .await
            .map_err(database_error)?;
    }
    sql::finish(&mut tx, order_id, request.payment_method, &totals, cart_id)
        .await
        .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;

    let order = load_order(&pool, order_id, Some(client_id)).await?;
    Ok((StatusCode::CREATED, Json(order)))
}

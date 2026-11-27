//! `/cart/items/{product_id}`: adding, changing and removing a product.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    cart_routes::load_cart,
    dtos::{Cart, SetQuantityRequest},
    repository,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `PUT /cart/items/{product_id}`: puts the product in the cart with this
/// quantity. The stock is not reserved: it is checked again when ordering.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/cart/items/{product_id}",
        tag = "Cart",
        params(("product_id" = i64, Path, description = "Product id")),
        request_body = SetQuantityRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Updated cart", body = Cart),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 404, description = "Unknown or inactive product"),
            (status = 409, description = "Not enough stock"),
            (status = 422, description = "Quantity below 1"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn set_item(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(product_id): Path<i64>,
    Json(request): Json<SetQuantityRequest>,
) -> Result<Json<Cart>, StatusCode> {
    user.require(Role::Client)?;
    if request.quantity < 1 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    let mut tx = pool.begin().await.map_err(database_error)?;
    let stock = repository::active_stock(&mut tx, product_id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    if request.quantity > stock {
        return Err(StatusCode::CONFLICT);
    }
    let cart_id = repository::open(&mut tx, user.user_id)
        .await
        .map_err(database_error)?;
    repository::set_quantity(&mut tx, cart_id, product_id, request.quantity)
        .await
        .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;

    load_cart(&pool, user.user_id).await
}

/// `DELETE /cart/items/{product_id}`: removes the product from the cart.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/cart/items/{product_id}",
        tag = "Cart",
        params(("product_id" = i64, Path, description = "Product id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Product removed"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 404, description = "Product not in the cart"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn remove_item(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(product_id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Client)?;
    if repository::remove_item(&pool, user.user_id, product_id)
        .await
        .map_err(database_error)?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

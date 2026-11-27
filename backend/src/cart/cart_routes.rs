//! `/cart`: reading and emptying the cart of the logged-in client.

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{dtos::Cart, repository};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

pub async fn load_cart(pool: &PgPool, client_id: i64) -> Result<Json<Cart>, StatusCode> {
    let lines = repository::lines(pool, client_id)
        .await
        .map_err(database_error)?;
    Ok(Json(Cart::new(lines)))
}

/// `GET /cart`: content of the cart, empty if nothing was added.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/cart",
        tag = "Cart",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Cart", body = Cart),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_cart(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<Cart>, StatusCode> {
    user.require(Role::Client)?;
    load_cart(&pool, user.user_id).await
}

/// `DELETE /cart`: empties the cart.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/cart",
        tag = "Cart",
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Cart emptied"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn clear_cart(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Client)?;
    repository::delete(&pool, user.user_id)
        .await
        .map_err(database_error)?;
    Ok(StatusCode::NO_CONTENT)
}

//! `POST /products/{id}/stock` (admin): receptions and inventory corrections.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Product, StockChange},
    product_repository, repository,
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

/// `POST /products/{id}/stock`: adds or removes units (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/products/{id}/stock",
        tag = "Products",
        params(("id" = i64, Path, description = "Product id")),
        request_body = StockChange,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Product with its new stock", body = Product),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown product"),
            (status = 409, description = "Not enough units to remove"),
            (status = 422, description = "Change missing or 0"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn change_stock(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(request): Json<StockChange>,
) -> Result<Json<Product>, StatusCode> {
    user.require(Role::Admin)?;
    if request.change == 0 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    if let Some(row) = product_repository::change_stock(&pool, id, request.change)
        .await
        .map_err(database_error)?
    {
        return Ok(Json(Product::new(row, true)));
    }
    // `repository::find_images` also tells whether the product exists.
    let known = repository::find_images(&pool, id)
        .await
        .map_err(database_error)?
        .is_some();
    Err(if known {
        StatusCode::CONFLICT
    } else {
        StatusCode::NOT_FOUND
    })
}

//! Creation, replacement and deletion of products (admin).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Product, ProductInput},
    product_repository,
    validation::validate,
};
use crate::{
    auth::extractor::AuthenticatedUser, errors::database_error, storage::local::LocalStorage,
    users::models::Role,
};

/// An unknown category is an invalid field, not a conflict.
fn save_error(error: sqlx::Error) -> StatusCode {
    match error.as_database_error() {
        Some(e) if e.is_foreign_key_violation() => StatusCode::UNPROCESSABLE_ENTITY,
        _ => database_error(error),
    }
}

/// `POST /products`: creates a product, without images (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/products",
        tag = "Products",
        request_body = ProductInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created product", body = Product),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "SKU already used"),
            (status = 422, description = "Invalid or missing field, or unknown category"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_product(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(input): Json<ProductInput>,
) -> Result<(StatusCode, Json<Product>), StatusCode> {
    user.require(Role::Admin)?;
    let input = validate(input)?;

    let row = product_repository::insert(&pool, &input)
        .await
        .map_err(save_error)?;
    Ok((StatusCode::CREATED, Json(Product::new(row, true))))
}

/// `PUT /products/{id}`: replaces every field but the images and the stock (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        put,
        path = "/products/{id}",
        tag = "Products",
        params(("id" = i64, Path, description = "Product id")),
        request_body = ProductInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Saved product", body = Product),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown product"),
            (status = 409, description = "SKU already used"),
            (status = 422, description = "Invalid or missing field, unknown category, or stock sent"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn update_product(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
    Json(input): Json<ProductInput>,
) -> Result<Json<Product>, StatusCode> {
    user.require(Role::Admin)?;
    if input.stock_quantity.is_some() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let input = validate(input)?;

    product_repository::update(&pool, id, &input)
        .await
        .map_err(save_error)?
        .map(|row| Json(Product::new(row, true)))
        .ok_or(StatusCode::NOT_FOUND)
}

/// `DELETE /products/{id}`: removes a product and its images (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        delete,
        path = "/products/{id}",
        tag = "Products",
        params(("id" = i64, Path, description = "Product id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Product deleted"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 404, description = "Unknown product"),
            (status = 409, description = "Product used by orders, carts, etc.: deactivate it instead"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn delete_product(
    State(pool): State<PgPool>,
    State(storage): State<LocalStorage>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;

    let images = product_repository::delete(&pool, id)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    storage.delete_all(&images).await;
    Ok(StatusCode::NO_CONTENT)
}

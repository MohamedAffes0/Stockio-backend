//! `GET /products` and `GET /products/{id}`: public, with more details for admins.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{ListProductsQuery, Product, ProductList},
    product_repository::{self, Filter},
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

fn is_admin(user: Option<AuthenticatedUser>) -> bool {
    user.is_some_and(|user| user.role == Role::Admin)
}

/// Turns the searched text into an `ILIKE` pattern, wildcards taken literally.
fn search_pattern(q: Option<&str>) -> Option<String> {
    let q = q?.trim();
    if q.is_empty() {
        return None;
    }
    let escaped = q
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    Some(format!("%{escaped}%"))
}

/// `GET /products`: paginated catalogue.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/products",
        tag = "Products",
        params(ListProductsQuery),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Products ordered by id", body = ProductList),
            (status = 401, description = "Invalid access token"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_products(
    State(pool): State<PgPool>,
    user: Option<AuthenticatedUser>,
    Query(query): Query<ListProductsQuery>,
) -> Result<Json<ProductList>, StatusCode> {
    let is_admin = is_admin(user);
    let filter = Filter {
        pattern: search_pattern(query.q.as_deref()),
        category_id: query.category_id,
        include_inactive: is_admin,
    };
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let rows = product_repository::list(&pool, &filter, limit, offset)
        .await
        .map_err(database_error)?;
    let total = product_repository::count(&pool, &filter)
        .await
        .map_err(database_error)?;

    let items = rows
        .into_iter()
        .map(|row| Product::new(row, is_admin))
        .collect();
    Ok(Json(ProductList { items, total }))
}

/// `GET /products/{id}`: one product.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/products/{id}",
        tag = "Products",
        params(("id" = i64, Path, description = "Product id")),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Product", body = Product),
            (status = 401, description = "Invalid access token"),
            (status = 404, description = "Unknown or inactive product"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_product(
    State(pool): State<PgPool>,
    user: Option<AuthenticatedUser>,
    Path(id): Path<i64>,
) -> Result<Json<Product>, StatusCode> {
    let is_admin = is_admin(user);
    product_repository::find(&pool, id)
        .await
        .map_err(database_error)?
        .filter(|row| is_admin || row.is_active)
        .map(|row| Json(Product::new(row, is_admin)))
        .ok_or(StatusCode::NOT_FOUND)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_the_search() {
        assert_eq!(search_pattern(Some("  ")), None);
        assert_eq!(
            search_pattern(Some(" 50%_a ")).as_deref(),
            Some("%50\\%\\_a%")
        );
    }
}

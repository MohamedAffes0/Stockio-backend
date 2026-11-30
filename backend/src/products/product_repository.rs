//! SQL queries on the products (images are in `repository.rs`).

use sqlx::{PgExecutor, PgPool};

use super::{
    dtos::{ProductCounts, ProductInput, ProductState},
    models::ProductRow,
};

/// SQL: `$column` of the best running promotion of the product, the one that
/// lasts longest among equals.
macro_rules! running_promo {
    ($column:literal) => {
        concat!(
            "(SELECT r.",
            $column,
            " FROM promotions r WHERE r.product_id = products.id \
                AND now() BETWEEN r.starts_at AND r.ends_at \
                ORDER BY r.discount_percent DESC, r.ends_at DESC LIMIT 1)"
        )
    };
}

macro_rules! columns {
    () => {
        concat!(
            "id, sku, name, category_id, brand, description, images, unit_price, cost_price, \
                is_perishable, stock_quantity, reorder_point, supplier_lead_days, is_active, \
                created_at, ",
            running_promo!("discount_percent"),
            " AS promo_percent, ",
            running_promo!("ends_at"),
            " AS promo_ends_at"
        )
    };
}

// The states of `ProductState`, shared with the counts.
macro_rules! out_of_stock {
    () => {
        "(is_active AND stock_quantity = 0)"
    };
}

macro_rules! low_stock {
    () => {
        "(is_active AND stock_quantity > 0 AND stock_quantity <= reorder_point)"
    };
}

macro_rules! on_promotion {
    () => {
        "(is_active AND EXISTS (SELECT 1 FROM promotions r WHERE r.product_id = products.id \
            AND now() BETWEEN r.starts_at AND r.ends_at))"
    };
}

/// `$1`: search pattern, `$2`: category, `$3`: include inactive products,
/// `$4`: state.
macro_rules! filter {
    () => {
        concat!(
            "($1::text IS NULL OR name ILIKE $1 OR sku ILIKE $1 OR brand ILIKE $1) \
                AND ($2::int IS NULL OR category_id = $2) AND ($3 OR is_active) \
                AND ($4::text IS NULL OR CASE $4 WHEN 'out_of_stock' THEN ",
            out_of_stock!(),
            " WHEN 'low_stock' THEN ",
            low_stock!(),
            " WHEN 'on_promotion' THEN ",
            on_promotion!(),
            " WHEN 'inactive' THEN NOT is_active END)"
        )
    };
}

pub struct Filter {
    /// `ILIKE` pattern.
    pub pattern: Option<String>,
    pub category_id: Option<i32>,
    pub include_inactive: bool,
    pub state: Option<ProductState>,
}

/// One page of products ordered by id.
pub async fn list(
    pool: &PgPool,
    filter: &Filter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<ProductRow>> {
    sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM products WHERE ",
        filter!(),
        " ORDER BY id LIMIT $5 OFFSET $6"
    ))
    .bind(&filter.pattern)
    .bind(filter.category_id)
    .bind(filter.include_inactive)
    .bind(filter.state.map(ProductState::as_str))
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &PgPool, filter: &Filter) -> sqlx::Result<i64> {
    sqlx::query_scalar(concat!("SELECT COUNT(*) FROM products WHERE ", filter!()))
        .bind(&filter.pattern)
        .bind(filter.category_id)
        .bind(filter.include_inactive)
        .bind(filter.state.map(ProductState::as_str))
        .fetch_one(pool)
        .await
}

/// Number of products in each state of `ProductState`.
pub async fn count_states(pool: &PgPool) -> sqlx::Result<ProductCounts> {
    sqlx::query_as(concat!(
        "SELECT COUNT(*) AS \"all\",
            COUNT(*) FILTER (WHERE ",
        out_of_stock!(),
        ") AS out_of_stock,
            COUNT(*) FILTER (WHERE ",
        low_stock!(),
        ") AS low_stock,
            COUNT(*) FILTER (WHERE ",
        on_promotion!(),
        ") AS on_promotion,
            COUNT(*) FILTER (WHERE NOT is_active) AS inactive
            FROM products"
    ))
    .fetch_one(pool)
    .await
}

pub async fn find(pool: &PgPool, id: i64) -> sqlx::Result<Option<ProductRow>> {
    sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM products WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// The active products in stock among `ids`, in no particular order.
pub async fn find_available(pool: &PgPool, ids: &[i64]) -> sqlx::Result<Vec<ProductRow>> {
    sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM products WHERE id = ANY($1) AND is_active AND stock_quantity > 0"
    ))
    .bind(ids)
    .fetch_all(pool)
    .await
}

/// Binds the fields of a `ProductInput`, stock excepted, to `$1`..`$11`.
macro_rules! bind_input {
    ($query:expr, $input:expr) => {
        $query
            .bind(&$input.sku)
            .bind(&$input.name)
            .bind($input.category_id)
            .bind(&$input.brand)
            .bind(&$input.description)
            .bind($input.unit_price)
            .bind($input.cost_price)
            .bind($input.is_perishable)
            .bind($input.reorder_point)
            .bind($input.supplier_lead_days)
            .bind($input.is_active)
    };
}

pub async fn insert(db: impl PgExecutor<'_>, input: &ProductInput) -> sqlx::Result<ProductRow> {
    let query = sqlx::query_as(concat!(
        "INSERT INTO products (sku, name, category_id, brand, description, unit_price, \
            cost_price, is_perishable, reorder_point, supplier_lead_days, is_active, stock_quantity) \
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) RETURNING ",
        columns!()
    ));
    bind_input!(query, input)
        .bind(input.stock_quantity.unwrap_or(0))
        .fetch_one(db)
        .await
}

/// Everything but the stock. Returns `None` if the product does not exist.
pub async fn update(
    db: impl PgExecutor<'_>,
    id: i64,
    input: &ProductInput,
) -> sqlx::Result<Option<ProductRow>> {
    let query = sqlx::query_as(concat!(
        "UPDATE products SET sku = $1, name = $2, category_id = $3, brand = $4, \
            description = $5, unit_price = $6, cost_price = $7, is_perishable = $8, \
            reorder_point = $9, supplier_lead_days = $10, is_active = $11 \
            WHERE id = $12 RETURNING ",
        columns!()
    ));
    bind_input!(query, input).bind(id).fetch_optional(db).await
}

/// Adds `change` to the stock in one statement, so that no concurrent order is
/// lost. `None` if the product does not exist or the result is out of range.
pub async fn change_stock(
    db: impl PgExecutor<'_>,
    id: i64,
    change: i32,
) -> sqlx::Result<Option<ProductRow>> {
    sqlx::query_as(concat!(
        "UPDATE products SET stock_quantity = stock_quantity + $2 \
            WHERE id = $1 AND stock_quantity::bigint + $2 BETWEEN 0 AND 2147483647 RETURNING ",
        columns!()
    ))
    .bind(id)
    .bind(change)
    .fetch_optional(db)
    .await
}

/// Returns the images of the deleted product, `None` if it does not exist.
pub async fn delete(pool: &PgPool, id: i64) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar("DELETE FROM products WHERE id = $1 RETURNING images")
        .bind(id)
        .fetch_optional(pool)
        .await
}

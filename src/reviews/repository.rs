//! SQL queries on the reviews.

use sqlx::PgPool;

use super::dtos::Review;

macro_rules! select_review {
    () => {
        "SELECT r.id, r.product_id, split_part(btrim(u.full_name), ' ', 1) AS author,
                r.rating, r.created_at "
    };
}

/// `None` for an unknown product, or an inactive one unless asked for.
pub async fn product_exists(pool: &PgPool, id: i64, include_inactive: bool) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM products WHERE id = $1 AND (is_active OR $2))")
        .bind(id)
        .bind(include_inactive)
        .fetch_one(pool)
        .await
}

pub async fn list(
    pool: &PgPool,
    product_id: i64,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Review>> {
    sqlx::query_as(concat!(
        select_review!(),
        "FROM reviews r JOIN users u ON u.id = r.client_id
            WHERE r.product_id = $1
            ORDER BY r.created_at DESC, r.id DESC LIMIT $2 OFFSET $3"
    ))
    .bind(product_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

/// Number of reviews, their average rounded to one decimal, and the number of
/// each rating from 1 to 5.
pub async fn summary(pool: &PgPool, product_id: i64) -> sqlx::Result<(i64, Option<f64>, Vec<i64>)> {
    sqlx::query_as(
        "SELECT COUNT(*), ROUND(AVG(rating), 1)::float8,
                ARRAY[COUNT(*) FILTER (WHERE rating = 1), COUNT(*) FILTER (WHERE rating = 2),
                    COUNT(*) FILTER (WHERE rating = 3), COUNT(*) FILTER (WHERE rating = 4),
                    COUNT(*) FILTER (WHERE rating = 5)]
            FROM reviews WHERE product_id = $1",
    )
    .bind(product_id)
    .fetch_one(pool)
    .await
}

pub async fn rating_of(
    pool: &PgPool,
    client_id: i64,
    product_id: i64,
) -> sqlx::Result<Option<i16>> {
    sqlx::query_scalar("SELECT rating FROM reviews WHERE client_id = $1 AND product_id = $2")
        .bind(client_id)
        .bind(product_id)
        .fetch_optional(pool)
        .await
}

/// Whether a delivered order of the client contains the product.
pub async fn has_received(pool: &PgPool, client_id: i64, product_id: i64) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM orders o JOIN order_items i ON i.order_id = o.id
            WHERE o.client_id = $1 AND i.product_id = $2 AND o.status = 'delivered')",
    )
    .bind(client_id)
    .bind(product_id)
    .fetch_one(pool)
    .await
}

/// Creates the review, or changes its rating (the first date is kept).
pub async fn save(
    pool: &PgPool,
    client_id: i64,
    product_id: i64,
    rating: i16,
) -> sqlx::Result<Review> {
    sqlx::query_as(concat!(
        "WITH r AS (
            INSERT INTO reviews (client_id, product_id, rating, created_at)
                VALUES ($1, $2, $3, now())
                ON CONFLICT (client_id, product_id) DO UPDATE SET rating = EXCLUDED.rating
                RETURNING id, client_id, product_id, rating, created_at
        ) ",
        select_review!(),
        "FROM r JOIN users u ON u.id = r.client_id"
    ))
    .bind(client_id)
    .bind(product_id)
    .bind(rating)
    .fetch_one(pool)
    .await
}

/// `author` restricts to the reviews of one client. Returns `false` if nothing
/// was deleted.
pub async fn delete(pool: &PgPool, id: i64, author: Option<i64>) -> sqlx::Result<bool> {
    let result =
        sqlx::query("DELETE FROM reviews WHERE id = $1 AND ($2::bigint IS NULL OR client_id = $2)")
            .bind(id)
            .bind(author)
            .execute(pool)
            .await?;
    Ok(result.rows_affected() == 1)
}

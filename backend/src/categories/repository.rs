//! SQL queries on the categories.

use sqlx::PgPool;

use super::models::Category;

pub async fn list(pool: &PgPool) -> sqlx::Result<Vec<Category>> {
    sqlx::query_as("SELECT id, name FROM categories ORDER BY id")
        .fetch_all(pool)
        .await
}

pub async fn find(pool: &PgPool, id: i32) -> sqlx::Result<Option<Category>> {
    sqlx::query_as("SELECT id, name FROM categories WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn insert(pool: &PgPool, name: &str) -> sqlx::Result<Category> {
    sqlx::query_as("INSERT INTO categories (name) VALUES ($1) RETURNING id, name")
        .bind(name)
        .fetch_one(pool)
        .await
}

/// Returns `None` if the category does not exist.
pub async fn rename(pool: &PgPool, id: i32, name: &str) -> sqlx::Result<Option<Category>> {
    sqlx::query_as("UPDATE categories SET name = $2 WHERE id = $1 RETURNING id, name")
        .bind(id)
        .bind(name)
        .fetch_optional(pool)
        .await
}

/// Returns `false` if the category does not exist.
pub async fn delete(pool: &PgPool, id: i32) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

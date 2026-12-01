//! SQL queries on the categories.

use sqlx::PgPool;

use super::models::Category;

pub async fn list(pool: &PgPool) -> sqlx::Result<Vec<Category>> {
    sqlx::query_as("SELECT id, name, icon FROM categories ORDER BY id")
        .fetch_all(pool)
        .await
}

/// With the number of products of each, for an admin.
pub async fn list_counted(pool: &PgPool) -> sqlx::Result<Vec<Category>> {
    sqlx::query_as(
        "SELECT c.id, c.name, c.icon, COUNT(p.id) AS product_count
            FROM categories c LEFT JOIN products p ON p.category_id = c.id
            GROUP BY c.id ORDER BY c.id",
    )
    .fetch_all(pool)
    .await
}

pub async fn find(pool: &PgPool, id: i32) -> sqlx::Result<Option<Category>> {
    sqlx::query_as("SELECT id, name, icon FROM categories WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn insert(pool: &PgPool, name: &str, icon: Option<&str>) -> sqlx::Result<Category> {
    sqlx::query_as("INSERT INTO categories (name, icon) VALUES ($1, $2) RETURNING id, name, icon")
        .bind(name)
        .bind(icon)
        .fetch_one(pool)
        .await
}

/// Keeps the current icon when `icon` is `None`. Returns the saved category and
/// its former icon, or `None` if the category does not exist.
pub async fn update(
    pool: &PgPool,
    id: i32,
    name: &str,
    icon: Option<&str>,
) -> sqlx::Result<Option<(Category, Option<String>)>> {
    let mut tx = pool.begin().await?;
    // Locked so that two replacements cannot return the same former icon.
    let former: Option<Option<String>> =
        sqlx::query_scalar("SELECT icon FROM categories WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some(former) = former else {
        return Ok(None);
    };
    let category = sqlx::query_as(
        "UPDATE categories SET name = $2, icon = COALESCE($3, icon) WHERE id = $1
            RETURNING id, name, icon",
    )
    .bind(id)
    .bind(name)
    .bind(icon)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some((category, former)))
}

/// Returns the icon of the removed category, or `None` if it does not exist.
pub async fn delete(pool: &PgPool, id: i32) -> sqlx::Result<Option<Option<String>>> {
    sqlx::query_scalar("DELETE FROM categories WHERE id = $1 RETURNING icon")
        .bind(id)
        .fetch_optional(pool)
        .await
}

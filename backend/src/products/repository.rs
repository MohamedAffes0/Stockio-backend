//! SQL of `products.images`.

use sqlx::{PgConnection, PgExecutor};

/// Image URLs of the product, `None` if it does not exist.
pub async fn find_images(
    db: impl PgExecutor<'_>,
    product_id: i64,
) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar("SELECT images FROM products WHERE id = $1")
        .bind(product_id)
        .fetch_optional(db)
        .await
}

/// Same for display: an inactive product only has images for admins.
pub async fn find_visible_images(
    db: impl PgExecutor<'_>,
    product_id: i64,
    include_inactive: bool,
) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar("SELECT images FROM products WHERE id = $1 AND (is_active OR $2)")
        .bind(product_id)
        .bind(include_inactive)
        .fetch_optional(db)
        .await
}

/// Same as `find_images`, locking the product until the end of the transaction so that
/// concurrent changes of the list are not lost.
pub async fn lock_images(
    db: &mut PgConnection,
    product_id: i64,
) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar("SELECT images FROM products WHERE id = $1 FOR UPDATE")
        .bind(product_id)
        .fetch_optional(db)
        .await
}

/// Replaces the list.
pub async fn set_images(
    db: &mut PgConnection,
    product_id: i64,
    images: &[String],
) -> sqlx::Result<()> {
    sqlx::query("UPDATE products SET images = $2 WHERE id = $1")
        .bind(product_id)
        .bind(images)
        .execute(db)
        .await?;
    Ok(())
}

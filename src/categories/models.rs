//! Data stored in the `categories` table.

use serde::Serialize;
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Category {
    pub id: i32,
    pub name: String,
    /// Path of its SVG icon, under `/uploads/categories/`.
    pub icon: Option<String>,
    /// Every product of the category, inactive ones included since they also
    /// prevent its deletion. Only in the list an admin reads.
    #[sqlx(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_count: Option<i64>,
}

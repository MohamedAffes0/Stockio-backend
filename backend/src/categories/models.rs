//! Data stored in the `categories` table.

use serde::Serialize;
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Category {
    pub id: i32,
    pub name: String,
    /// Name of the icon shown by the frontend.
    pub icon: Option<String>,
}

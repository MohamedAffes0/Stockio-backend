//! Data stored in the `categories` table.

use serde::Serialize;
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Category {
    pub id: i32,
    pub name: String,
}

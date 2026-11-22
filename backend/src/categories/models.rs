//! Data stored in the `categories` table.

use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Serialize, FromRow, ToSchema)]
pub struct Category {
    pub id: i32,
    pub name: String,
}

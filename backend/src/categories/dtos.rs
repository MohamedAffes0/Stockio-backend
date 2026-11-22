//! Request body of the category routes.

use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct CategoryInput {
    /// Unique name.
    pub name: String,
}

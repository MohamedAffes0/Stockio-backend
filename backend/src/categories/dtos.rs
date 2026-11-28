//! Request body of the category routes.

use serde::Deserialize;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CategoryInput {
    /// Unique name.
    pub name: String,
    /// Icon name: lower case letters, digits, `-` and `_`, 32 at most. Omit or
    /// send `null` to leave empty.
    #[cfg_attr(feature = "openapi", schema(example = "cup-soda"))]
    pub icon: Option<String>,
}

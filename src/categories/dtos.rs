//! Request body of the category routes (documentation only).

/// `multipart/form-data` fields of `POST` and `PUT`.
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[allow(dead_code)]
pub struct CategoryUpload {
    /// Unique name.
    pub name: String,
    /// SVG file, 64 KB at most, without script.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<String>, format = Binary))]
    pub icon: Option<Vec<u8>>,
}

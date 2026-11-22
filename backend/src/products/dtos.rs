use utoipa::ToSchema;

/// Form of `POST /products/{id}/images` (documentation only).
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct ProductImagesForm {
    /// JPEG, PNG, GIF or WebP files, 5 MB each at most.
    #[schema(value_type = Vec<String>, format = Binary)]
    pub images: Vec<Vec<u8>>,
}

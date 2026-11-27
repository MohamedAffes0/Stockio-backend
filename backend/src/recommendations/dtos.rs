//! Query and response bodies of the suggestion routes.

use serde::{Deserialize, Serialize};

use crate::products::dtos::Product;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct RecommendationQuery {
    /// Number of suggestions, 50 at most.
    pub k: Option<usize>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Recommendation {
    pub product: Product,
    /// The client has already bought this product.
    pub already_bought: bool,
    /// Cart product this one is often bought with (cart suggestions only).
    pub related_to_product_id: Option<i64>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct RecommendationList {
    /// `history`, `profile`, `anonymous`, `empty_cart`, or `unavailable` when
    /// the ML service does not answer.
    pub mode: String,
    /// Best suggestion first.
    pub items: Vec<Recommendation>,
}

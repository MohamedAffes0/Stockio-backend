//! `GET /shipping`: public, so that the shop can announce the fee.

use axum::{Json, extract::State};

use super::{dtos::ShippingTerms, shipping::ShippingRules};

/// `GET /shipping`: flat fee and free shipping threshold.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/shipping",
        tag = "Orders",
        responses((status = 200, description = "Shipping terms", body = ShippingTerms))
    )
)]
pub async fn get_shipping(State(shipping): State<ShippingRules>) -> Json<ShippingTerms> {
    let (fee, free_threshold) = shipping.terms();
    Json(ShippingTerms {
        fee,
        free_threshold,
    })
}

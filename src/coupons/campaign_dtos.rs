//! Bodies of the coupon targeting and campaign routes.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::dtos::Coupon;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct CandidatesQuery {
    /// Number of clients: 140 by default, 500 at most.
    pub k: Option<usize>,
    /// Planned discount, a whole number from 1 to 100: 10 by default.
    pub discount_percent: Option<u32>,
    /// Planned minimum order in whole TND: 0 by default.
    pub min_order_amount: Option<u32>,
}

/// Answer of the ML service to `POST /coupon/candidates`.
#[derive(Deserialize)]
pub struct MlCandidates {
    pub model_version: String,
    pub candidates: Vec<MlCandidate>,
}

#[derive(Deserialize)]
pub struct MlCandidate {
    pub client_id: i64,
    pub uplift_score: f64,
    pub p_treated: f64,
    pub p_control: f64,
    pub recency_days: i64,
}

#[derive(FromRow)]
pub struct ClientContact {
    pub client_id: i64,
    pub full_name: String,
    pub email: String,
    pub has_open_coupon: bool,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Candidate {
    pub client_id: i64,
    pub full_name: String,
    pub email: String,
    /// The client already has an unused personal coupon that has not ended.
    pub has_open_coupon: bool,
    /// Estimated effect of the coupon, from -1 to 1.
    pub uplift_score: f64,
    /// Estimated probability of ordering with the coupon.
    pub p_treated: f64,
    /// Estimated probability of ordering without it.
    pub p_control: f64,
    /// Days since the last order.
    pub recency_days: i64,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CandidateList {
    pub model_version: String,
    /// `false` outside 5-50 % and 0-200 TND, never seen in training:
    /// the scores are then only indicative.
    pub known_offer: bool,
    /// Most responsive first.
    pub items: Vec<Candidate>,
}

/// The same personal coupon for several clients.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CampaignInput {
    /// 1 to 500 clients; each gets the code `<prefix>-<client id>`.
    pub client_ids: Vec<i64>,
    #[cfg_attr(feature = "openapi", schema(example = "RETOUR"))]
    pub code_prefix: String,
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "10"))]
    pub discount_percent: Decimal,
    /// In TND, 0 when omitted.
    #[serde(default)]
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "50.000"))]
    pub min_order_amount: Decimal,
    pub starts_at: DateTime<Utc>,
    /// After `starts_at`.
    pub ends_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Campaign {
    pub created: usize,
    pub coupons: Vec<Coupon>,
}

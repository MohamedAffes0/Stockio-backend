//! Request and response bodies of the promotion routes.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::models::{PromotionRow, StateCounts};
use crate::orders::pricing::percent_of;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListPromotionsQuery {
    pub product_id: Option<i64>,
    /// Admins only: restrict to the running ones. Others always get only those.
    pub running: Option<bool>,
    /// Admins only: restrict to one state.
    pub state: Option<PromotionState>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of promotions to skip.
    pub offset: Option<i64>,
}

/// Where a promotion stands in time.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub enum PromotionState {
    Running,
    Scheduled,
    Ended,
}

impl PromotionState {
    /// Value compared with the state computed in SQL.
    pub fn as_sql(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Scheduled => "scheduled",
            Self::Ended => "ended",
        }
    }
}

/// Whole promotion, used to create and to replace one.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PromotionInput {
    pub product_id: i64,
    /// Above 0, 100 at most, 2 decimals at most.
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "15"))]
    pub discount_percent: Decimal,
    pub starts_at: DateTime<Utc>,
    /// After `starts_at`.
    pub ends_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Promotion {
    pub id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub product_sku: String,
    /// Main image of the product, if it has one.
    pub product_image: Option<String>,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub unit_price: Decimal,
    /// Price of one unit with this promotion.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub promo_price: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub discount_percent: Decimal,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub is_running: bool,
}

impl From<PromotionRow> for Promotion {
    fn from(row: PromotionRow) -> Self {
        Self {
            id: row.id,
            product_id: row.product_id,
            product_name: row.product_name,
            product_sku: row.product_sku,
            product_image: row.product_image,
            unit_price: row.unit_price,
            promo_price: row.unit_price - percent_of(row.unit_price, row.discount_percent),
            discount_percent: row.discount_percent,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
            is_running: row.is_running,
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PromotionList {
    /// Latest start first.
    pub items: Vec<Promotion>,
    /// Number of promotions matching the filters, all pages included.
    pub total: i64,
}

/// Number beside each tab of the promotions.
#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PromotionCounts {
    pub running: i64,
    pub scheduled: i64,
    pub ended: i64,
}

impl From<StateCounts> for PromotionCounts {
    fn from(counts: StateCounts) -> Self {
        Self {
            running: counts.running,
            scheduled: counts.scheduled,
            ended: counts.ended,
        }
    }
}

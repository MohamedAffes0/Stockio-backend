//! Request and response bodies of the coupon routes.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::models::CouponRow;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListCouponsQuery {
    /// Personal coupons of this client.
    pub client_id: Option<i64>,
    /// Restrict to the running ones (clients always get only those).
    pub running: Option<bool>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of coupons to skip.
    pub offset: Option<i64>,
}

/// Whole coupon, used to create and to replace one.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CouponInput {
    /// Unique, saved in upper case: letters, digits, `-` and `_`, 32 at most.
    #[cfg_attr(feature = "openapi", schema(example = "ETE27"))]
    pub code: String,
    /// Above 0, 100 at most, 2 decimals at most.
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "10"))]
    pub discount_percent: Decimal,
    /// Minimum amount after promotions, in TND. 0 when omitted.
    #[serde(default)]
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "50.000"))]
    pub min_order_amount: Decimal,
    pub starts_at: DateTime<Utc>,
    /// After `starts_at`.
    pub ends_at: DateTime<Utc>,
    /// Owner of a personal coupon, omitted for a public one.
    pub client_id: Option<i64>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Coupon {
    pub id: i64,
    pub code: String,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub discount_percent: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub min_order_amount: Decimal,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    /// `null` for a public coupon.
    pub client_id: Option<i64>,
    pub is_running: bool,
    /// Admins only: orders using it, cancelled ones excluded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub times_used: Option<i64>,
}

impl Coupon {
    pub fn new(row: CouponRow, is_admin: bool) -> Self {
        Self {
            id: row.id,
            code: row.code,
            discount_percent: row.discount_percent,
            min_order_amount: row.min_order_amount,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
            client_id: row.client_id,
            is_running: row.is_running,
            times_used: is_admin.then_some(row.times_used),
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CouponList {
    /// Latest start first.
    pub items: Vec<Coupon>,
    /// Number of coupons matching the filters, all pages included.
    pub total: i64,
}

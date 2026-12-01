//! Request and response bodies of the coupon routes.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::models::{CouponRow, TabCounts};

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListCouponsQuery {
    /// Personal coupons of this client.
    pub client_id: Option<i64>,
    /// Restrict to the running ones (clients always get only those).
    pub running: Option<bool>,
    /// Admins only: restrict to one tab of the admin list.
    pub tab: Option<CouponTab>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of coupons to skip.
    pub offset: Option<i64>,
}

/// Tabs of the admin list. `general` and `personal` leave out the ended ones.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub enum CouponTab {
    Running,
    General,
    Personal,
    Ended,
}

impl CouponTab {
    /// Value compared with the tab computed in SQL.
    pub fn as_sql(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::General => "general",
            Self::Personal => "personal",
            Self::Ended => "ended",
        }
    }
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
    /// `running`, `scheduled` or `ended`.
    pub state: String,
    /// Admins only: owner of a personal coupon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Admins only: orders using it, cancelled ones excluded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub times_used: Option<i64>,
    /// Admins only: date of the latest of those orders.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<DateTime<Utc>>,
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
            state: row.state,
            client_name: row.client_name.filter(|_| is_admin),
            times_used: is_admin.then_some(row.times_used),
            last_used_at: row.last_used_at.filter(|_| is_admin),
        }
    }
}

/// Number beside each tab of the coupons.
#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CouponCounts {
    pub running: i64,
    /// Public coupons not ended.
    pub general: i64,
    /// Personal coupons not ended.
    pub personal: i64,
    pub ended: i64,
    /// Personal coupons not ended that an order already used.
    pub personal_used: i64,
}

impl From<TabCounts> for CouponCounts {
    fn from(counts: TabCounts) -> Self {
        Self {
            running: counts.running,
            general: counts.general,
            personal: counts.personal,
            ended: counts.ended,
            personal_used: counts.personal_used,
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

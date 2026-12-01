//! A coupon with its usage.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::FromRow;

#[derive(FromRow)]
pub struct CouponRow {
    pub id: i64,
    pub code: String,
    pub discount_percent: Decimal,
    pub min_order_amount: Decimal,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub client_id: Option<i64>,
    pub is_running: bool,
    /// `running`, `scheduled` or `ended`.
    pub state: String,
    /// Full name of the owner of a personal coupon.
    pub client_name: Option<String>,
    /// Orders using it, cancelled ones excluded.
    pub times_used: i64,
    /// Date of the latest of those orders.
    pub last_used_at: Option<DateTime<Utc>>,
}

/// Coupons per tab of the admin list.
#[derive(FromRow)]
pub struct TabCounts {
    pub running: i64,
    pub general: i64,
    pub personal: i64,
    pub ended: i64,
    pub personal_used: i64,
}

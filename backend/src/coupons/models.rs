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
    /// Orders using it, cancelled ones excluded.
    pub times_used: i64,
}

//! A promotion joined with its product.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::FromRow;

#[derive(FromRow)]
pub struct PromotionRow {
    pub id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub product_sku: String,
    /// Main image of the product.
    pub product_image: Option<String>,
    pub unit_price: Decimal,
    pub discount_percent: Decimal,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub is_running: bool,
}

/// Number of promotions in each state.
#[derive(FromRow)]
pub struct StateCounts {
    pub running: i64,
    pub scheduled: i64,
    pub ended: i64,
}

//! Data stored in the `products` table.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::FromRow;

#[derive(FromRow)]
pub struct ProductRow {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    pub brand: Option<String>,
    pub description: Option<String>,
    pub images: Vec<String>,
    pub unit_price: Decimal,
    pub cost_price: Decimal,
    pub is_perishable: bool,
    pub stock_quantity: i32,
    pub reorder_point: i32,
    pub supplier_lead_days: i16,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    /// Best running promotion, `None` without one.
    pub promo_percent: Option<Decimal>,
    pub promo_ends_at: Option<DateTime<Utc>>,
}

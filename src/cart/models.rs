//! A line of `cart_items`, with the current data of its product.

use rust_decimal::Decimal;
use sqlx::FromRow;

#[derive(FromRow)]
pub struct CartLine {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub image: Option<String>,
    pub unit_price: Decimal,
    pub quantity: i32,
    pub stock_quantity: i32,
    pub is_active: bool,
    /// Best running promotion, `0` without one.
    pub promo_percent: Decimal,
}

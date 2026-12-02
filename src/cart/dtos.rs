//! Request and response bodies of the cart routes.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::models::CartLine;
use crate::orders::pricing::percent_of;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SetQuantityRequest {
    /// New quantity of the product in the cart, at least 1.
    pub quantity: i32,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CartItem {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    /// Main image of the product.
    pub image: Option<String>,
    /// Current price: the cart does not freeze it.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub unit_price: Decimal,
    pub quantity: i32,
    /// Price times quantity, before the promotion.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub subtotal: Decimal,
    /// Running promotion, `0` without one.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub promo_percent: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub discount_amount: Decimal,
    /// What the line costs: subtotal minus discount.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub total: Decimal,
    /// `false` if the product is inactive or its stock is now too low.
    pub available: bool,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Cart {
    /// In the order the products were added.
    pub items: Vec<CartItem>,
    /// Amounts of the available items; coupon and shipping come with the order.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub subtotal: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub discount_total: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub total: Decimal,
}

impl From<CartLine> for CartItem {
    fn from(line: CartLine) -> Self {
        let subtotal = line.unit_price * Decimal::from(line.quantity);
        let discount_amount = percent_of(subtotal, line.promo_percent);
        Self {
            subtotal,
            promo_percent: line.promo_percent,
            discount_amount,
            total: subtotal - discount_amount,
            available: line.is_active && line.stock_quantity >= line.quantity,
            product_id: line.product_id,
            sku: line.sku,
            name: line.name,
            image: line.image,
            unit_price: line.unit_price,
            quantity: line.quantity,
        }
    }
}

impl Cart {
    pub fn new(lines: Vec<CartLine>) -> Self {
        let items: Vec<CartItem> = lines.into_iter().map(CartItem::from).collect();
        // Starts at `0.000`: amounts in TND keep 3 decimals.
        let sum = |amount: fn(&CartItem) -> Decimal| {
            items
                .iter()
                .filter(|item| item.available)
                .fold(Decimal::new(0, 3), |sum, item| sum + amount(item))
        };
        let subtotal = sum(|item| item.subtotal);
        let discount_total = sum(|item| item.discount_amount);
        Self {
            items,
            subtotal,
            discount_total,
            total: subtotal - discount_total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(price: &str, quantity: i32, stock_quantity: i32, is_active: bool) -> CartLine {
        CartLine {
            product_id: 1,
            sku: "A".into(),
            name: "A".into(),
            image: None,
            unit_price: price.parse().unwrap(),
            quantity,
            stock_quantity,
            is_active,
            promo_percent: Decimal::ZERO,
        }
    }

    #[test]
    fn applies_the_promotion() {
        let mut promoted = line("4.955", 1, 5, true);
        promoted.promo_percent = Decimal::TEN;
        let cart = Cart::new(vec![promoted, line("1.000", 1, 5, true)]);
        assert_eq!(cart.subtotal.to_string(), "5.955");
        assert_eq!(cart.discount_total.to_string(), "0.496");
        assert_eq!(cart.total.to_string(), "5.459");
    }

    #[test]
    fn totals_the_available_items_only() {
        let cart = Cart::new(vec![
            line("4.950", 3, 3, true),
            line("1.000", 2, 1, true),
            line("9.000", 1, 5, false),
        ]);
        let available: Vec<bool> = cart.items.iter().map(|item| item.available).collect();
        assert_eq!(available, [true, false, false]);
        assert_eq!(cart.total.to_string(), "14.850");
        assert_eq!(Cart::new(Vec::new()).total.to_string(), "0.000");
    }
}

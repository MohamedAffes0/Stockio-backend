//! Request and response bodies of the cart routes.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::models::CartLine;

#[derive(Deserialize, ToSchema)]
pub struct SetQuantityRequest {
    /// New quantity of the product in the cart, at least 1.
    pub quantity: i32,
}

#[derive(Serialize, ToSchema)]
pub struct CartItem {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    /// Main image of the product.
    pub image: Option<String>,
    /// Current price: the cart does not freeze it.
    #[schema(value_type = String)]
    pub unit_price: Decimal,
    pub quantity: i32,
    #[schema(value_type = String)]
    pub subtotal: Decimal,
    /// `false` if the product is inactive or its stock is now too low.
    pub available: bool,
}

#[derive(Serialize, ToSchema)]
pub struct Cart {
    /// In the order the products were added.
    pub items: Vec<CartItem>,
    /// Sum of the available items, before discounts and shipping.
    #[schema(value_type = String)]
    pub total: Decimal,
}

impl From<CartLine> for CartItem {
    fn from(line: CartLine) -> Self {
        Self {
            subtotal: line.unit_price * Decimal::from(line.quantity),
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
        let total = items
            .iter()
            .filter(|item| item.available)
            .fold(Decimal::new(0, 3), |sum, item| sum + item.subtotal);
        Self { items, total }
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
        }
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

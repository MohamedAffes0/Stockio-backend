//! Checks applied to a product before it is saved.

use axum::http::StatusCode;
use rust_decimal::Decimal;

use super::dtos::ProductInput;
use crate::users::validation::required;

/// Rejects what the database would refuse and trims the texts.
pub fn validate(mut input: ProductInput) -> Result<ProductInput, StatusCode> {
    input.sku = required(&input.sku)?.to_owned();
    input.name = required(&input.name)?.to_owned();
    input.brand = optional(input.brand);
    input.description = optional(input.description);

    let numbers_ok = input.stock_quantity.is_none_or(|stock| stock >= 0)
        && input.reorder_point >= 0
        && input.supplier_lead_days >= 0
        && valid_price(input.unit_price)
        && valid_price(input.cost_price);
    if numbers_ok {
        Ok(input)
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    }
}

/// A blank text is an empty field.
fn optional(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// Fits `NUMERIC(10,3)` without being rounded.
pub fn valid_price(price: Decimal) -> bool {
    price >= Decimal::ZERO && price < Decimal::from(10_000_000) && price.normalize().scale() <= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_prices() {
        let price = |text: &str| valid_price(text.parse().unwrap());
        assert!(price("0") && price("4.950") && price("1.5000") && price("9999999.999"));
        assert!(!price("-1") && !price("1.2345") && !price("10000000"));
    }
}

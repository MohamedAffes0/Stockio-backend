//! Checks applied before saving a coupon.

use axum::http::StatusCode;

use super::dtos::CouponInput;
use crate::{products::validation::valid_price, promotions::validation::valid_discount};

const MAX_CODE_LENGTH: usize = 32;

/// Rejects what the database would refuse and normalizes the code.
pub fn validate(mut input: CouponInput) -> Result<CouponInput, StatusCode> {
    // Checkout searches the code in upper case.
    input.code = input.code.trim().to_uppercase();
    let valid = valid_code(&input.code)
        && valid_discount(input.discount_percent)
        && valid_price(input.min_order_amount)
        && input.ends_at > input.starts_at;
    if valid {
        Ok(input)
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    }
}

fn valid_code(code: &str) -> bool {
    (1..=MAX_CODE_LENGTH).contains(&code.len())
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_codes() {
        assert!(valid_code("ETE27") && valid_code("WB-000_1"));
        assert!(!valid_code("") && !valid_code("A B") && !valid_code("ÉTÉ"));
        assert!(!valid_code(&"A".repeat(33)));
    }
}

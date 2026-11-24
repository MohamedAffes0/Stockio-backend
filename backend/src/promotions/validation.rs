//! Checks applied before saving a promotion.

use axum::http::StatusCode;
use rust_decimal::Decimal;

use super::dtos::PromotionInput;

/// Rejects what the table would refuse, or silently round.
pub fn validate(input: &PromotionInput) -> Result<(), StatusCode> {
    let valid = valid_discount(input.discount_percent) && input.ends_at > input.starts_at;
    valid.then_some(()).ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

/// Above 0, 100 at most, and fits `NUMERIC(5,2)` without being rounded.
pub fn valid_discount(percent: Decimal) -> bool {
    percent > Decimal::ZERO && percent <= Decimal::ONE_HUNDRED && percent.normalize().scale() <= 2
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, Utc};

    use super::*;

    #[test]
    fn checks_percent_and_dates() {
        let check = |percent: &str, hours| {
            let starts_at = Utc::now();
            validate(&PromotionInput {
                product_id: 1,
                discount_percent: percent.parse().unwrap(),
                starts_at,
                ends_at: starts_at + TimeDelta::hours(hours),
            })
            .is_ok()
        };
        assert!(check("0.01", 1));
        assert!(check("100.000", 1));
        assert!(!check("0", 1));
        assert!(!check("100.01", 1));
        assert!(!check("10.005", 1));
        assert!(!check("10", 0));
    }
}

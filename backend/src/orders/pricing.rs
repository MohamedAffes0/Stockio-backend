//! Amounts of an order: promotions per line first, then the coupon.

use rust_decimal::{Decimal, RoundingStrategy};

use super::shipping::ShippingRules;

/// SQL: best running promotion of the product `p`, `0` without one.
macro_rules! best_promotion {
    () => {
        "COALESCE((SELECT MAX(r.discount_percent) FROM promotions r
            WHERE r.product_id = p.id AND now() BETWEEN r.starts_at AND r.ends_at), 0)"
    };
}
pub(crate) use best_promotion;

/// A product being ordered.
#[derive(sqlx::FromRow)]
pub struct Line {
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub stock_quantity: i32,
    pub is_active: bool,
    /// Best running promotion, `0` without one.
    pub promo_percent: Decimal,
}

impl Line {
    pub fn gross(&self) -> Decimal {
        self.unit_price * Decimal::from(self.quantity)
    }

    pub fn promo_discount(&self) -> Decimal {
        percent_of(self.gross(), self.promo_percent)
    }
}

/// `percent`% of an amount, rounded to the millime.
pub fn percent_of(amount: Decimal, percent: Decimal) -> Decimal {
    (amount * percent / Decimal::ONE_HUNDRED)
        .round_dp_with_strategy(3, RoundingStrategy::MidpointAwayFromZero)
}

pub struct Totals {
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub shipping_fee: Decimal,
    pub total: Decimal,
}

/// Amount after the promotions, on which coupons apply.
pub fn after_promotions(lines: &[Line]) -> Decimal {
    lines.iter().fold(Decimal::new(0, 3), |sum, line| {
        sum + line.gross() - line.promo_discount()
    })
}

pub fn totals(lines: &[Line], coupon_percent: Option<Decimal>, shipping: &ShippingRules) -> Totals {
    let subtotal = lines
        .iter()
        .fold(Decimal::new(0, 3), |sum, line| sum + line.gross());
    let base = after_promotions(lines);
    let coupon = coupon_percent.map_or(Decimal::new(0, 3), |p| percent_of(base, p));
    let net = base - coupon;
    let shipping_fee = shipping.fee_for(net);
    Totals {
        subtotal,
        discount_total: subtotal - net,
        shipping_fee,
        total: net + shipping_fee,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stacks_promotion_and_coupon() {
        let line = |price: &str, quantity, promo: &str| Line {
            product_id: 1,
            quantity,
            unit_price: price.parse().unwrap(),
            stock_quantity: 10,
            is_active: true,
            promo_percent: promo.parse().unwrap(),
        };
        let rules = ShippingRules::from_env().unwrap();
        let lines = [line("100.000", 2, "10"), line("4.955", 1, "10")];

        // 204.955 - (20.000 + 0.496), then 10% of 184.459.
        let result = totals(&lines, Some(Decimal::TEN), &rules);
        assert_eq!(result.subtotal.to_string(), "204.955");
        assert_eq!(result.discount_total.to_string(), "38.942");
        assert_eq!(result.shipping_fee.to_string(), "0.000");
        assert_eq!(result.total.to_string(), "166.013");
    }
}

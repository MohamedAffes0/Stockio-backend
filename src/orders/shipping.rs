//! Shipping fee, configured by environment variables.

use std::env;

use anyhow::{Context, bail};
use rust_decimal::Decimal;

pub const GOVERNORATES: [&str; 24] = [
    "Tunis",
    "Ariana",
    "Ben Arous",
    "Manouba",
    "Nabeul",
    "Zaghouan",
    "Bizerte",
    "Béja",
    "Jendouba",
    "Le Kef",
    "Siliana",
    "Sousse",
    "Monastir",
    "Mahdia",
    "Sfax",
    "Kairouan",
    "Kasserine",
    "Sidi Bouzid",
    "Gabès",
    "Médenine",
    "Tataouine",
    "Gafsa",
    "Tozeur",
    "Kébili",
];

#[derive(Clone)]
pub struct ShippingRules {
    fee: Decimal,
    /// Shipping is free from this amount after discounts.
    free_threshold: Decimal,
}

impl ShippingRules {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            fee: amount("SHIPPING_FEE", "7.000")?,
            free_threshold: amount("FREE_SHIPPING_THRESHOLD", "150.000")?,
        })
    }

    pub fn terms(&self) -> (Decimal, Decimal) {
        (self.fee, self.free_threshold)
    }

    pub fn fee_for(&self, net: Decimal) -> Decimal {
        if net >= self.free_threshold {
            Decimal::new(0, 3)
        } else {
            self.fee
        }
    }
}

/// A positive amount in TND; an empty variable means the default.
fn amount(name: &str, default: &str) -> anyhow::Result<Decimal> {
    let text = env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default.into());
    let value: Decimal = text
        .trim()
        .parse()
        .with_context(|| format!("{name}: `{text}` is not an amount"))?;
    if value < Decimal::ZERO || value.normalize().scale() > 3 {
        bail!("{name}: expected a positive amount with 3 decimals at most");
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_shipping_from_the_threshold() {
        let rules = ShippingRules {
            fee: "7.000".parse().unwrap(),
            free_threshold: "150".parse().unwrap(),
        };
        let fee = |net: &str| rules.fee_for(net.parse().unwrap()).to_string();
        assert_eq!(fee("149.999"), "7.000");
        assert_eq!(fee("150"), "0.000");
    }
}

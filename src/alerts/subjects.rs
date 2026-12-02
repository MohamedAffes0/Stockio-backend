//! What an alert is about, with what an admin needs to act on it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Days of demand ordered on top of the supplier delay. Same rule as the ML job
/// writing the alerts (`stockio/jobs/alerts.py`): keep both in step.
const BUFFER_DAYS: f64 = 14.0;
/// Smallest order of an empty product nobody is expected to ask for.
const MIN_EMPTY_ORDER: i64 = 10;

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductSubject {
    pub sku: String,
    pub stock_quantity: i32,
    pub supplier_lead_days: i16,
    pub reorder_point: i32,
    /// Average forecast demand, `null` without any forecast.
    pub mean_daily: Option<f64>,
    /// Days the stock lasts, `null` without any expected demand.
    #[serde(default)]
    pub cover_days: Option<f64>,
    /// Units to order, `null` when the stock lasts the supplier delay.
    #[serde(default)]
    pub suggested_quantity: Option<i64>,
}

impl ProductSubject {
    /// Fills the two figures computed from the stored values.
    pub fn complete(&mut self) {
        let mean = self.mean_daily.unwrap_or(0.0);
        let stock = f64::from(self.stock_quantity);
        let lead = f64::from(self.supplier_lead_days);
        let wanted = ((lead + BUFFER_DAYS) * mean - stock).ceil() as i64;
        self.cover_days = (mean > 0.0).then(|| stock / mean);
        self.suggested_quantity = if self.stock_quantity == 0 {
            Some(if mean > 0.0 {
                wanted
            } else {
                i64::from(self.reorder_point).max(MIN_EMPTY_ORDER)
            })
        } else {
            self.cover_days
                .is_some_and(|cover| cover < lead)
                .then_some(wanted)
        };
    }
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DeliverySubject {
    pub governorate: Option<String>,
    pub carrier_name: Option<String>,
    /// `assigned`, `in_transit`, `delivered` or `failed`.
    pub status: String,
    pub promised_at: Option<DateTime<Utc>>,
    pub distance_km: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cover and suggested quantity with 9 days of supplier delay.
    fn computed(stock_quantity: i32, mean_daily: Option<f64>) -> (Option<f64>, Option<i64>) {
        let mut product = ProductSubject {
            sku: "ALI-0017".to_owned(),
            stock_quantity,
            supplier_lead_days: 9,
            reorder_point: 25,
            mean_daily,
            cover_days: None,
            suggested_quantity: None,
        };
        product.complete();
        (product.cover_days, product.suggested_quantity)
    }

    #[test]
    fn suggests_the_delay_and_buffer_demand_missing_from_the_stock() {
        assert_eq!(computed(60, Some(20.0)), (Some(3.0), Some(400)));
        assert_eq!(computed(180, Some(20.0)), (Some(9.0), None));
        assert_eq!(computed(60, None), (None, None));
    }

    #[test]
    fn always_suggests_an_order_for_an_empty_product() {
        assert_eq!(computed(0, Some(0.5)).1, Some(12));
        assert_eq!(computed(0, None).1, Some(25));
    }
}

//! Request and response bodies of the delivery routes.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::models::{DelayReason, Delivery, DeliveryState, DeliveryStatus};

/// Who delivers, and when it is promised.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Plan {
    pub carrier_id: i64,
    pub promised_at: DateTime<Utc>,
    /// At most one decimal.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<String>, example = "42.5"))]
    pub distance_km: Option<Decimal>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct AssignRequest {
    pub order_id: i64,
    #[serde(flatten)]
    pub plan: Plan,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProgressRequest {
    pub status: DeliveryStatus,
    /// Required when the delivery failed, optional when it arrived late.
    pub delay_reason: Option<DelayReason>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct RatingRequest {
    /// From 1 to 5.
    pub rating: i16,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListDeliveriesQuery {
    pub status: Option<DeliveryStatus>,
    pub order_id: Option<i64>,
    pub state: Option<DeliveryState>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of deliveries to skip.
    pub offset: Option<i64>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DeliveryList {
    pub items: Vec<Delivery>,
    /// Number of deliveries matching the filters, all pages included.
    pub total: i64,
}

/// Numbers beside the tabs of the deliveries.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DeliveryCounts {
    /// Assigned or in transit.
    pub in_progress: i64,
    /// Confirmed orders without a delivery.
    pub to_assign: i64,
    pub delivered_today: i64,
    pub failed: i64,
}

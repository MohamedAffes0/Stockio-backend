//! Request and response bodies of the order routes.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::models::{Order, OrderItem, OrderStatus, PaymentMethod};
use crate::deliveries::models::Delivery;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CreateOrderRequest {
    /// Delivery governorate; the one of the profile when omitted.
    pub governorate: Option<String>,
    /// Street, city and anything useful to the carrier (300 characters at most).
    pub delivery_address: String,
    /// Phone to call at delivery; the one of the account when omitted.
    pub delivery_phone: Option<String>,
    pub payment_method: PaymentMethod,
    /// Public coupon, or personal coupon of the client.
    pub coupon_code: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct UpdateStatusRequest {
    pub status: OrderStatus,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListOrdersQuery {
    pub status: Option<OrderStatus>,
    /// Only the confirmed orders without a delivery.
    pub to_assign: Option<bool>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of orders to skip.
    pub offset: Option<i64>,
}

/// Number of orders in each status.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OrderCounts {
    pub all: i64,
    pub pending: i64,
    pub confirmed: i64,
    pub shipped: i64,
    pub delivered: i64,
    pub cancelled: i64,
    pub returned: i64,
}

/// What the shop charges for shipping.
#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ShippingTerms {
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub fee: Decimal,
    /// Shipping is free from this amount after discounts.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub free_threshold: Decimal,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OrderList {
    pub items: Vec<Order>,
    /// Number of orders matching the filter, all pages included.
    pub total: i64,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OrderDetails {
    #[serde(flatten)]
    pub order: Order,
    pub items: Vec<OrderItem>,
    /// `null` before a carrier is assigned.
    pub delivery: Option<Delivery>,
}

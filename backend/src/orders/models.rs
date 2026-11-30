//! Values and rows of the `orders`, `order_items` and `transactions` tables.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Values of the `orders.status` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
    Cancelled,
    Returned,
}

impl OrderStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Confirmed => "confirmed",
            Self::Shipped => "shipped",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
            Self::Returned => "returned",
        }
    }

    /// Steps of the life of an order; `Cancelled` and `Returned` are final.
    pub fn can_become(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Pending, Self::Confirmed | Self::Cancelled)
                | (Self::Confirmed, Self::Shipped | Self::Cancelled)
                | (Self::Shipped, Self::Delivered | Self::Returned)
                | (Self::Delivered, Self::Returned)
        )
    }
}

/// Values of the `transactions.method` column.
#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Card,
    CashOnDelivery,
    EDinar,
    BankTransfer,
}

impl PaymentMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::CashOnDelivery => "cash_on_delivery",
            Self::EDinar => "e_dinar",
            Self::BankTransfer => "bank_transfer",
        }
    }
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Order {
    pub id: i64,
    pub client_id: i64,
    /// Full name of the client's account.
    pub client_name: String,
    /// Units ordered, all lines together.
    pub item_count: i64,
    /// `pending`, `confirmed`, `shipped`, `delivered`, `cancelled` or `returned`.
    pub status: String,
    pub ordered_at: DateTime<Utc>,
    pub governorate: String,
    pub delivery_address: Option<String>,
    pub delivery_phone: Option<String>,
    /// Sum of the items before any discount.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub subtotal: Decimal,
    /// Promotions and coupon together.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub discount_total: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub shipping_fee: Decimal,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub total: Decimal,
    pub coupon_code: Option<String>,
    pub payment_method: Option<String>,
    /// `pending`, `paid`, `failed` or `refunded`.
    pub payment_status: Option<String>,
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OrderItem {
    pub product_id: i64,
    pub name: String,
    pub quantity: i32,
    /// Price when the order was placed, before the promotion.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub unit_price: Decimal,
    /// Promotion on the whole line (the coupon is not split between lines).
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub discount_amount: Decimal,
}

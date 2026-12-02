//! Values and rows of the `deliveries` table.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Values of the `deliveries.status` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Assigned,
    InTransit,
    Delivered,
    Failed,
}

impl DeliveryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Assigned => "assigned",
            Self::InTransit => "in_transit",
            Self::Delivered => "delivered",
            Self::Failed => "failed",
        }
    }

    /// Status the delivery must have to move to this one.
    pub fn previous(self) -> Option<Self> {
        match self {
            Self::Assigned => None,
            Self::InTransit => Some(Self::Assigned),
            Self::Delivered | Self::Failed => Some(Self::InTransit),
        }
    }
}

/// Deliveries of a tab that one status cannot select.
#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum DeliveryState {
    /// Assigned or in transit; those at risk first, then the most urgent.
    InProgress,
    /// Delivered since the start of the Tunisian day.
    DeliveredToday,
    /// Delivered or failed, the most recent first (history of a carrier).
    Finished,
}

impl DeliveryState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::DeliveredToday => "delivered_today",
            Self::Finished => "finished",
        }
    }
}

/// Values of the `deliveries.delay_reason` column.
#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum DelayReason {
    Trafic,
    Meteo,
    ClientAbsent,
    AdresseIncorrecte,
    Panne,
    Autre,
}

impl DelayReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trafic => "trafic",
            Self::Meteo => "meteo",
            Self::ClientAbsent => "client_absent",
            Self::AdresseIncorrecte => "adresse_incorrecte",
            Self::Panne => "panne",
            Self::Autre => "autre",
        }
    }
}

/// A delivery with what is needed to carry it out.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Delivery {
    pub id: i64,
    pub order_id: i64,
    pub carrier_id: Option<i64>,
    pub carrier_company: Option<String>,
    pub carrier_phone: Option<String>,
    /// `assigned`, `in_transit`, `delivered` or `failed`.
    pub status: String,
    pub shipped_at: Option<DateTime<Utc>>,
    pub promised_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    /// When it ended, for a delivered or failed one. A failure has no date of
    /// its own, so it is the one it was shipped.
    pub finished_at: Option<DateTime<Utc>>,
    #[cfg_attr(feature = "openapi", schema(value_type = Option<String>))]
    pub distance_km: Option<Decimal>,
    pub delay_reason: Option<String>,
    pub client_rating: Option<i16>,
    /// An alert says this delivery risks being late; alerts are for admins, so
    /// `false` for clients and carriers.
    pub delay_alert: bool,
    pub client_name: String,
    pub governorate: String,
    pub delivery_address: Option<String>,
    pub delivery_phone: Option<String>,
    /// Order total if it is still to be paid on delivery, otherwise `0`.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub amount_to_collect: Decimal,
    /// Total of the order.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub order_total: Decimal,
    /// Method of the last payment of the order: `card`, `cash_on_delivery`,
    /// `e_dinar` or `bank_transfer`.
    pub payment_method: Option<String>,
}

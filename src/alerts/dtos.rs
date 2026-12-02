//! Query and response bodies of the alert routes.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, types::Json};

use super::subjects::{DeliverySubject, ProductSubject};

#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    StockoutRisk,
    Overstock,
    DeliveryDelayRisk,
    ChurnRisk,
}

impl AlertType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StockoutRisk => "stockout_risk",
            Self::Overstock => "overstock",
            Self::DeliveryDelayRisk => "delivery_delay_risk",
            Self::ChurnRisk => "churn_risk",
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

#[derive(Clone, Copy, Default, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Open,
    Resolved,
    All,
}

impl Status {
    /// `None` keeps both.
    pub fn resolved(self) -> Option<bool> {
        match self {
            Self::Open => Some(false),
            Self::Resolved => Some(true),
            Self::All => None,
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListAlertsQuery {
    #[serde(rename = "type")]
    #[cfg_attr(feature = "openapi", param(rename = "type", inline))]
    pub alert_type: Option<AlertType>,
    #[cfg_attr(feature = "openapi", param(inline))]
    pub severity: Option<Severity>,
    /// `open` by default.
    #[cfg_attr(feature = "openapi", param(inline))]
    pub status: Option<Status>,
    /// Only the alerts about this product.
    pub product_id: Option<i64>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of alerts to skip.
    pub offset: Option<i64>,
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Alert {
    pub id: i64,
    pub alert_type: String,
    /// `product`, `delivery` or `client`.
    pub entity_type: String,
    pub entity_id: i64,
    /// Product or client name, `null` for a delivery or a deleted entity.
    pub entity_name: Option<String>,
    pub severity: String,
    pub message: String,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
    /// Current state of the product, `null` for another entity.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<ProductSubject>))]
    pub product: Option<Json<ProductSubject>>,
    /// `null` unless the alert is about a delivery.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<DeliverySubject>))]
    pub delivery: Option<Json<DeliverySubject>>,
}

impl Alert {
    /// Fills what SQL does not compute.
    pub fn completed(mut self) -> Self {
        if let Some(product) = &mut self.product {
            product.complete();
        }
        self
    }
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct AlertList {
    /// Most severe first, then most recent.
    pub items: Vec<Alert>,
    /// Number of alerts matching the filters, all pages included.
    pub total: i64,
}

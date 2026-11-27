//! Query and response bodies of the alert routes.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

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
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct AlertList {
    /// Most severe first, then most recent.
    pub items: Vec<Alert>,
    /// Number of alerts matching the filters, all pages included.
    pub total: i64,
}

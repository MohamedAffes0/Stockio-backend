//! Query and response bodies of the forecast routes.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct WindowQuery {
    /// First day (`YYYY-MM-DD`), today by default.
    pub from: Option<NaiveDate>,
    /// Number of days: 28 by default, 90 at most.
    pub days: Option<i32>,
}

/// Order of the products; those without any demand come last.
#[derive(Clone, Copy, Default, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    /// Shortest cover first.
    #[default]
    CoverAsc,
    /// Longest cover first.
    CoverDesc,
    /// Highest expected demand first.
    DemandDesc,
}

impl Sort {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CoverAsc => "cover_asc",
            Self::CoverDesc => "cover_desc",
            Self::DemandDesc => "demand_desc",
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListForecastsQuery {
    /// First day (`YYYY-MM-DD`), today by default.
    pub from: Option<NaiveDate>,
    /// Number of days: 28 by default, 90 at most.
    pub days: Option<i32>,
    pub category_id: Option<i32>,
    /// `cover_asc` by default.
    #[cfg_attr(feature = "openapi", param(inline))]
    pub sort: Option<Sort>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of products to skip.
    pub offset: Option<i64>,
}

/// Expected demand of one product over the window, compared with its stock.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductDemand {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub stock_quantity: i32,
    pub supplier_lead_days: i16,
    /// Units expected over the forecast days of the window.
    pub predicted_total: f64,
    pub mean_daily: f64,
    /// Days the stock lasts at that rate, `null` without any demand.
    pub cover_days: Option<f64>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ForecastList {
    pub from: NaiveDate,
    pub days: i32,
    /// Last day forecast for any product: older than `from` means outdated.
    pub last_forecast_date: Option<NaiveDate>,
    /// Model of the latest computed forecasts, `null` without any.
    pub model_version: Option<String>,
    /// In the requested order.
    pub items: Vec<ProductDemand>,
    /// Number of products with a forecast in the window.
    pub total: i64,
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DailyForecast {
    pub target_date: NaiveDate,
    pub predicted_qty: f32,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductForecast {
    pub product_id: i64,
    pub from: NaiveDate,
    pub days: i32,
    /// Ordered by date; days without a forecast are absent.
    pub items: Vec<DailyForecast>,
}

/// `GET /forecast/status` of the ML service.
#[derive(Deserialize)]
pub struct MlForecastStatus {
    running: bool,
    /// Path of the model file on the ML side.
    latest_model: Option<String>,
    forecast_to: Option<NaiveDate>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ForecastJobStatus {
    /// A forecast or alert job is running.
    pub running: bool,
    /// Name of the model used by a refresh, `null` if none was trained.
    pub model: Option<String>,
    /// Last day of the latest forecast run.
    pub forecast_to: Option<NaiveDate>,
}

impl From<MlForecastStatus> for ForecastJobStatus {
    fn from(status: MlForecastStatus) -> Self {
        Self {
            running: status.running,
            // The path would expose the ML server's directories.
            model: status.latest_model.and_then(|path| {
                let name = std::path::Path::new(&path).file_stem()?;
                Some(name.to_string_lossy().into_owned())
            }),
            forecast_to: status.forecast_to,
        }
    }
}

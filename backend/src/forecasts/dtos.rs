//! Query and response bodies of the forecast routes.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WindowQuery {
    /// First day (`YYYY-MM-DD`), today by default.
    pub from: Option<NaiveDate>,
    /// Number of days: 28 by default, 90 at most.
    pub days: Option<i32>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListForecastsQuery {
    /// First day (`YYYY-MM-DD`), today by default.
    pub from: Option<NaiveDate>,
    /// Number of days: 28 by default, 90 at most.
    pub days: Option<i32>,
    pub category_id: Option<i32>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of products to skip.
    pub offset: Option<i64>,
}

/// Expected demand of one product over the window, compared with its stock.
#[derive(Serialize, FromRow, ToSchema)]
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

#[derive(Serialize, ToSchema)]
pub struct ForecastList {
    pub from: NaiveDate,
    pub days: i32,
    /// Last day forecast for any product: older than `from` means outdated.
    pub last_forecast_date: Option<NaiveDate>,
    /// Shortest cover first.
    pub items: Vec<ProductDemand>,
    /// Number of products with a forecast in the window.
    pub total: i64,
}

#[derive(Serialize, FromRow, ToSchema)]
pub struct DailyForecast {
    pub target_date: NaiveDate,
    pub predicted_qty: f32,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct ProductForecast {
    pub product_id: i64,
    pub from: NaiveDate,
    pub days: i32,
    /// Ordered by date; days without a forecast are absent.
    pub items: Vec<DailyForecast>,
}

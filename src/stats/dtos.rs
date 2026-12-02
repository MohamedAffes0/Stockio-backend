//! Query and response bodies of the statistics routes.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct PeriodQuery {
    /// First day (`YYYY-MM-DD`): 29 days before `to` by default.
    pub from: Option<NaiveDate>,
    /// Last day, included: today by default.
    pub to: Option<NaiveDate>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct TopProductsQuery {
    /// First day (`YYYY-MM-DD`): 29 days before `to` by default.
    pub from: Option<NaiveDate>,
    /// Last day, included: today by default.
    pub to: Option<NaiveDate>,
    /// Number of products: 10 by default, 50 at most.
    pub limit: Option<i64>,
}

/// Orders placed during the period.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OrderFigures {
    pub total: i64,
    pub pending: i64,
    pub confirmed: i64,
    pub shipped: i64,
    pub delivered: i64,
    pub cancelled: i64,
    pub returned: i64,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub sales: Decimal,
    /// Average of the orders counted in `sales`, `null` without any.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<String>))]
    pub average_order: Option<Decimal>,
}

/// State right now, whatever the period.
#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CurrentState {
    /// Orders waiting for their confirmation.
    pub pending_orders: i64,
    /// Orders pending or confirmed.
    pub orders_to_process: i64,
    /// Deliveries assigned or in transit.
    pub deliveries_in_progress: i64,
    /// Active products without stock.
    pub out_of_stock: i64,
    /// Active products in stock, at or below their reorder point.
    pub low_stock: i64,
    /// Open `stockout_risk` and `overstock` alerts.
    pub open_stock_alerts: i64,
    /// Open `delivery_delay_risk` alerts.
    pub open_delay_alerts: i64,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Overview {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub orders: OrderFigures,
    /// Client accounts created during the period.
    pub new_clients: i64,
    pub current: CurrentState,
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DailySales {
    pub day: NaiveDate,
    /// Orders counted in `sales`.
    pub orders: i64,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub sales: Decimal,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SalesSeries {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Every day of the period, in order.
    pub items: Vec<DailySales>,
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductSales {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub units: i64,
    /// After promotions; coupons and shipping apply to orders, not to lines.
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub sales: Decimal,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TopProducts {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Highest sales first.
    pub items: Vec<ProductSales>,
}

//! Request and response bodies of the product routes.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::models::ProductRow;
use crate::orders::pricing::percent_of;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListProductsQuery {
    /// Text searched in the name, the SKU and the brand, ignoring case.
    pub q: Option<String>,
    pub category_id: Option<i32>,
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of products to skip.
    pub offset: Option<i64>,
    /// Only the products in this state (admin).
    pub state: Option<ProductState>,
}

/// What an admin follows in the catalogue. All but `inactive` are about active
/// products, counted as in `GET /stats/overview`.
#[derive(Clone, Copy, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum ProductState {
    OutOfStock,
    /// In stock, at or below the reorder point.
    LowStock,
    OnPromotion,
    Inactive,
}

impl ProductState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OutOfStock => "out_of_stock",
            Self::LowStock => "low_stock",
            Self::OnPromotion => "on_promotion",
            Self::Inactive => "inactive",
        }
    }
}

/// Number of products in each state, whatever the search.
#[derive(Serialize, sqlx::FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductCounts {
    /// Inactive products included.
    pub all: i64,
    pub out_of_stock: i64,
    pub low_stock: i64,
    pub on_promotion: i64,
    pub inactive: i64,
}

/// Product used to create and to replace one. Images and later stock changes
/// have their own routes.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductInput {
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    /// Omit or send `null` to leave empty.
    pub brand: Option<String>,
    /// Omit or send `null` to leave empty.
    pub description: Option<String>,
    /// Selling price in TND, 3 decimals at most.
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "4.950"))]
    pub unit_price: Decimal,
    /// Purchase price in TND, 3 decimals at most.
    #[cfg_attr(feature = "openapi", schema(value_type = String, example = "3.500"))]
    pub cost_price: Decimal,
    pub is_perishable: bool,
    /// Initial stock, at creation only (0 when omitted). `PUT` refuses it: it
    /// would overwrite the orders placed meanwhile.
    pub stock_quantity: Option<i32>,
    pub reorder_point: i32,
    pub supplier_lead_days: i16,
    /// Inactive products are only visible to admins.
    pub is_active: bool,
}

/// Units received or removed.
#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StockChange {
    /// Added to the stock, negative to remove units; not 0.
    #[cfg_attr(feature = "openapi", schema(example = 50))]
    pub change: i32,
}

/// Fields that only admins receive.
#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Management {
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub cost_price: Decimal,
    pub stock_quantity: i32,
    pub reorder_point: i32,
    pub supplier_lead_days: i16,
    pub is_active: bool,
    /// Days the stock lasts at the demand forecast for the next 28 days. Only
    /// read by the two `GET` routes; `null` without any expected demand.
    pub cover_days: Option<f64>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Product {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    pub brand: Option<String>,
    pub description: Option<String>,
    /// Image URLs, main one first.
    pub images: Vec<String>,
    #[cfg_attr(feature = "openapi", schema(value_type = String))]
    pub unit_price: Decimal,
    /// Running promotion; the three `promo_*` fields are `null` without one.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<String>))]
    pub promo_percent: Option<Decimal>,
    /// Price of one unit with the promotion.
    #[cfg_attr(feature = "openapi", schema(value_type = Option<String>))]
    pub promo_price: Option<Decimal>,
    pub promo_ends_at: Option<DateTime<Utc>>,
    pub is_perishable: bool,
    pub in_stock: bool,
    pub created_at: DateTime<Utc>,
    #[serde(flatten)]
    pub management: Option<Management>,
}

impl Product {
    pub fn new(row: ProductRow, is_admin: bool) -> Self {
        let management = is_admin.then_some(Management {
            cost_price: row.cost_price,
            stock_quantity: row.stock_quantity,
            reorder_point: row.reorder_point,
            supplier_lead_days: row.supplier_lead_days,
            is_active: row.is_active,
            cover_days: None,
        });
        Self {
            id: row.id,
            sku: row.sku,
            name: row.name,
            category_id: row.category_id,
            brand: row.brand,
            description: row.description,
            images: row.images,
            unit_price: row.unit_price,
            promo_percent: row.promo_percent,
            promo_price: row
                .promo_percent
                .map(|percent| row.unit_price - percent_of(row.unit_price, percent)),
            promo_ends_at: row.promo_ends_at,
            is_perishable: row.is_perishable,
            in_stock: row.stock_quantity > 0,
            created_at: row.created_at,
            management,
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProductList {
    pub items: Vec<Product>,
    /// Number of products matching the filters, all pages included.
    pub total: i64,
}

/// Form of `POST /products/{id}/images` (documentation only).
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[allow(dead_code)]
pub struct ProductImagesForm {
    /// JPEG, PNG, GIF or WebP files, 5 MB each at most.
    #[cfg_attr(feature = "openapi", schema(value_type = Vec<String>, format = Binary))]
    pub images: Vec<Vec<u8>>,
}

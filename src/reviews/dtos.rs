//! Request and response bodies of the review routes.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ReviewRequest {
    /// From 1 to 5.
    pub rating: i16,
}

#[derive(Serialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Review {
    pub id: i64,
    pub product_id: i64,
    /// First name only: this list is public.
    pub author: String,
    pub rating: i16,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ReviewList {
    /// Average of all the ratings, `null` without any.
    pub average: Option<f64>,
    pub total: i64,
    /// Number of ratings of 1, 2, 3, 4 and 5, in this order.
    pub distribution: Vec<i64>,
    /// Rating given by the connected client, `null` for anyone else or without one.
    pub own_rating: Option<i16>,
    /// Most recent first.
    pub items: Vec<Review>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::IntoParams))]
#[cfg_attr(feature = "openapi", into_params(parameter_in = Query))]
pub struct ListReviewsQuery {
    /// Page size: 20 by default, 100 at most.
    pub limit: Option<i64>,
    /// Number of reviews to skip.
    pub offset: Option<i64>,
}

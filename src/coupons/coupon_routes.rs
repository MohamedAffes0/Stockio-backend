//! `GET /coupons` and `GET /coupons/{id}`: admins and clients.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{Coupon, CouponCounts, CouponList, ListCouponsQuery},
    repository::{self, Filter},
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

/// `None` for an admin, the client's id otherwise; carriers are refused.
fn viewer(user: &AuthenticatedUser) -> Result<Option<i64>, StatusCode> {
    if user.role == Role::Admin {
        return Ok(None);
    }
    user.require(Role::Client)?;
    Ok(Some(user.user_id))
}

/// `GET /coupons`: every coupon for admins, the usable ones for a client.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/coupons",
        tag = "Coupons",
        params(ListCouponsQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Coupons", body = CouponList),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Carrier account"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_coupons(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListCouponsQuery>,
) -> Result<Json<CouponList>, StatusCode> {
    let filter = Filter {
        viewer: viewer(&user)?,
        client_id: query.client_id,
        running_only: query.running.unwrap_or(false),
        // Clients only see usable coupons anyway.
        tab: query.tab.filter(|_| user.role == Role::Admin),
    };
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let rows = repository::list(&pool, &filter, limit, offset)
        .await
        .map_err(database_error)?;
    let total = repository::count(&pool, &filter)
        .await
        .map_err(database_error)?;
    let is_admin = filter.viewer.is_none();
    Ok(Json(CouponList {
        items: rows
            .into_iter()
            .map(|row| Coupon::new(row, is_admin))
            .collect(),
        total,
    }))
}

/// `GET /coupons/counts`: coupons per tab (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/coupons/counts",
        tag = "Coupons",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Counts", body = CouponCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_coupons(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<CouponCounts>, StatusCode> {
    user.require(Role::Admin)?;
    repository::counts(&pool)
        .await
        .map(|counts| Json(counts.into()))
        .map_err(database_error)
}

/// `GET /coupons/{id}`: one coupon.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/coupons/{id}",
        tag = "Coupons",
        params(("id" = i64, Path, description = "Coupon id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Coupon", body = Coupon),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Carrier account"),
            (status = 404, description = "Unknown, or not usable by this client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_coupon(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<Coupon>, StatusCode> {
    let viewer = viewer(&user)?;
    repository::find(&pool, id, viewer)
        .await
        .map_err(database_error)?
        .map(|row| Json(Coupon::new(row, viewer.is_none())))
        .ok_or(StatusCode::NOT_FOUND)
}

//! `GET /promotions` and `GET /promotions/{id}`: public.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{ListPromotionsQuery, Promotion, PromotionCounts, PromotionList},
    repository::{self, Filter},
};
use crate::{auth::extractor::AuthenticatedUser, errors::database_error, users::models::Role};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

/// `GET /promotions`: running promotions; admins also see past and future ones.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/promotions",
        tag = "Promotions",
        params(ListPromotionsQuery),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Promotions", body = PromotionList),
            (status = 401, description = "Invalid access token"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_promotions(
    State(pool): State<PgPool>,
    user: Option<AuthenticatedUser>,
    Query(query): Query<ListPromotionsQuery>,
) -> Result<Json<PromotionList>, StatusCode> {
    let public_only = !user.is_some_and(|user| user.role == Role::Admin);
    let filter = Filter {
        product_id: query.product_id,
        public_only,
        running_only: query.running.unwrap_or(false),
        // Others only see the running ones anyway.
        state: query.state.filter(|_| !public_only),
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
    Ok(Json(PromotionList {
        items: rows.into_iter().map(Promotion::from).collect(),
        total,
    }))
}

/// `GET /promotions/{id}`: one promotion.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/promotions/{id}",
        tag = "Promotions",
        params(("id" = i64, Path, description = "Promotion id")),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Promotion", body = Promotion),
            (status = 401, description = "Invalid access token"),
            (status = 404, description = "Unknown, or not running and not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_promotion(
    State(pool): State<PgPool>,
    user: Option<AuthenticatedUser>,
    Path(id): Path<i64>,
) -> Result<Json<Promotion>, StatusCode> {
    let public_only = !user.is_some_and(|user| user.role == Role::Admin);
    repository::find(&pool, id, public_only)
        .await
        .map_err(database_error)?
        .map(|row| Json(row.into()))
        .ok_or(StatusCode::NOT_FOUND)
}

/// `GET /promotions/counts`: promotions per state (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/promotions/counts",
        tag = "Promotions",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Counts", body = PromotionCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_promotions(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<PromotionCounts>, StatusCode> {
    user.require(Role::Admin)?;
    repository::counts(&pool)
        .await
        .map(|counts| Json(counts.into()))
        .map_err(database_error)
}

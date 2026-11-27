//! `GET /recommendations` (public) and `GET /cart/recommendations` (client).
//! A failure of the ML service gives an empty list: the shop keeps working.

use std::collections::HashMap;

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use chrono::Utc;
use sqlx::PgPool;

use super::{
    dtos::{Recommendation, RecommendationList, RecommendationQuery},
    ml_request::{MlProfile, MlRequest, MlResponse},
};
use crate::{
    auth::extractor::AuthenticatedUser,
    cart, clients,
    errors::database_error,
    ml::client::MlClient,
    products::{dtos::Product, product_repository},
    users::models::Role,
};

const DEFAULT_HOME: usize = 12;
const DEFAULT_CART: usize = 6;
/// Largest `k` accepted by the ML service.
const MAX_K: usize = 50;
/// Asked on top of `k`: the ML data may list products that are now sold out.
const MARGIN: usize = 5;

/// Request for a client: history, current cart and, with consent, profile.
async fn client_request(pool: &PgPool, client_id: i64) -> Result<MlRequest, StatusCode> {
    let profile = clients::repository::find(pool, client_id)
        .await
        .map_err(database_error)?;
    let lines = cart::repository::lines(pool, client_id)
        .await
        .map_err(database_error)?;
    Ok(MlRequest {
        client_id: Some(client_id),
        cart_product_ids: lines.iter().map(|line| line.product_id).collect(),
        k: 0,
        profile: profile
            .map(|profile| MlProfile::new(profile, Utc::now().date_naive()))
            .unwrap_or_default(),
    })
}

/// Asks the ML service and completes its answer with the current products.
async fn suggest(
    pool: &PgPool,
    ml: &MlClient,
    path: &str,
    mut request: MlRequest,
    k: usize,
) -> Result<Json<RecommendationList>, StatusCode> {
    request.k = (k + MARGIN).min(MAX_K);
    let answer: MlResponse = match ml.post(path, &request).await {
        Ok(answer) => answer,
        Err(error) => {
            tracing::warn!(%error, "no suggestions from the ML service");
            return Ok(Json(RecommendationList {
                mode: "unavailable".into(),
                items: Vec::new(),
            }));
        }
    };

    let ids: Vec<i64> = answer.items.iter().map(|item| item.product_id).collect();
    let mut products: HashMap<i64, _> = product_repository::find_available(pool, &ids)
        .await
        .map_err(database_error)?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    // The ML order is the ranking.
    let items = answer
        .items
        .into_iter()
        .filter_map(|item| {
            let row = products.remove(&item.product_id)?;
            Some(Recommendation {
                product: Product::new(row, false),
                already_bought: item.already_bought,
                related_to_product_id: item.related_to_product_id,
            })
        })
        .take(k)
        .collect();
    Ok(Json(RecommendationList {
        mode: answer.mode,
        items,
    }))
}

/// `GET /recommendations`: suggestions for the home page, personal for a client.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/recommendations",
        tag = "Recommendations",
        params(RecommendationQuery),
        security((), ("bearer_auth" = [])),
        responses(
            (status = 200, description = "Suggested products, 12 by default", body = RecommendationList),
            (status = 401, description = "Invalid access token"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn home_recommendations(
    State(pool): State<PgPool>,
    State(ml): State<MlClient>,
    user: Option<AuthenticatedUser>,
    Query(query): Query<RecommendationQuery>,
) -> Result<Json<RecommendationList>, StatusCode> {
    // Admins and carriers see what a visitor sees.
    let request = match user.filter(|user| user.role == Role::Client) {
        Some(user) => client_request(&pool, user.user_id).await?,
        None => MlRequest::default(),
    };
    let k = query.k.unwrap_or(DEFAULT_HOME).clamp(1, MAX_K);
    suggest(&pool, &ml, "/recommendations", request, k).await
}

/// `GET /cart/recommendations`: products that go with the cart.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/cart/recommendations",
        tag = "Recommendations",
        params(RecommendationQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Suggested products, 6 by default", body = RecommendationList),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not a client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn cart_recommendations(
    State(pool): State<PgPool>,
    State(ml): State<MlClient>,
    user: AuthenticatedUser,
    Query(query): Query<RecommendationQuery>,
) -> Result<Json<RecommendationList>, StatusCode> {
    user.require(Role::Client)?;
    let request = client_request(&pool, user.user_id).await?;
    let k = query.k.unwrap_or(DEFAULT_CART).clamp(1, MAX_K);
    suggest(&pool, &ml, "/recommendations/cart", request, k).await
}

//! `GET /coupons/candidates` (admin): clients a coupon would most likely bring
//! back, according to the ML service. Nothing is created here.

use std::{collections::HashMap, time::Duration};

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    campaign_dtos::{Candidate, CandidateList, CandidatesQuery, MlCandidates},
    campaign_repository,
};
use crate::{
    auth::extractor::AuthenticatedUser,
    errors::database_error,
    ml::{client::MlClient, errors::job_error},
    users::models::Role,
};

const DEFAULT_K: usize = 140;
const MAX_K: usize = 500;
/// Asked in addition, to replace clients deleted since the ML data was read.
const SPARE: usize = 20;
const DEFAULT_DISCOUNT: u32 = 10;
const MAX_MINIMUM: u32 = 1_000_000;
/// Every client with an order is scored.
const TIMEOUT: Duration = Duration::from_secs(30);
/// Offers of the training campaigns (`Stockio-ml/db/generate_data.py`): others
/// are allowed but flagged.
fn known_offer(discount: u32, minimum: u32) -> bool {
    (5..=50).contains(&discount) && minimum <= 200
}

/// `GET /coupons/candidates`: most responsive clients first (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/coupons/candidates",
        tag = "Coupons",
        params(CandidatesQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Candidates", body = CandidateList),
            (status = 400, description = "Invalid parameter"),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 422, description = "Discount outside 1..100, or minimum above 1000000"),
            (status = 500, description = "Internal error"),
            (status = 503, description = "ML service unavailable or without model")
        )
    )
)]
pub async fn list_candidates(
    State(pool): State<PgPool>,
    State(ml): State<MlClient>,
    user: AuthenticatedUser,
    Query(query): Query<CandidatesQuery>,
) -> Result<Json<CandidateList>, StatusCode> {
    user.require(Role::Admin)?;
    let k = query.k.unwrap_or(DEFAULT_K).clamp(1, MAX_K);
    let discount = query.discount_percent.unwrap_or(DEFAULT_DISCOUNT);
    let minimum = query.min_order_amount.unwrap_or(0);
    if !(1..=100).contains(&discount) || minimum > MAX_MINIMUM {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    let path = format!(
        "/coupon/candidates?k={}&discount_percent={discount}&min_order_amount={minimum}",
        k + SPARE
    );
    let scored: MlCandidates = ml.compute(&path, TIMEOUT).await.map_err(job_error)?;

    let ids: Vec<i64> = scored.candidates.iter().map(|c| c.client_id).collect();
    let mut contacts: HashMap<_, _> = campaign_repository::contacts(&pool, &ids)
        .await
        .map_err(database_error)?
        .into_iter()
        .map(|contact| (contact.client_id, contact))
        .collect();
    // The ML order is kept.
    let items = scored
        .candidates
        .into_iter()
        .filter_map(|c| {
            let contact = contacts.remove(&c.client_id)?;
            Some(Candidate {
                client_id: c.client_id,
                full_name: contact.full_name,
                email: contact.email,
                has_open_coupon: contact.has_open_coupon,
                uplift_score: c.uplift_score,
                p_treated: c.p_treated,
                p_control: c.p_control,
                recency_days: c.recency_days,
            })
        })
        .take(k)
        .collect();
    Ok(Json(CandidateList {
        known_offer: known_offer(discount, minimum),
        model_version: scored.model_version,
        items,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_offers_outside_the_training_campaigns() {
        assert!(known_offer(5, 0) && known_offer(37, 120) && known_offer(50, 200));
        assert!(!known_offer(4, 0) && !known_offer(51, 0) && !known_offer(10, 201));
    }
}

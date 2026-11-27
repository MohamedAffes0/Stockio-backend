//! `POST /coupons/campaigns` (admin): one personal coupon per chosen client.

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{
    admin_routes::save_error,
    campaign_dtos::{Campaign, CampaignInput},
    campaign_repository,
    dtos::{Coupon, CouponInput},
    validation::validate,
};
use crate::{auth::extractor::AuthenticatedUser, users::models::Role};

const MAX_CLIENTS: usize = 500;

/// Shared fields of the coupons (`code` is the prefix) and the clients, each
/// one once. `422` if one of the codes would be invalid.
fn prepare(input: CampaignInput) -> Result<(CouponInput, Vec<i64>), StatusCode> {
    let mut ids = input.client_ids;
    ids.sort_unstable();
    ids.dedup();
    let longest = match ids.last() {
        Some(&id) if ids.len() <= MAX_CLIENTS && ids[0] > 0 => id,
        _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
    };
    let prefix = input.code_prefix.trim().to_uppercase();
    if prefix.is_empty() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    // The longest code is checked with the rules of a single coupon.
    let mut template = validate(CouponInput {
        code: format!("{prefix}-{longest}"),
        discount_percent: input.discount_percent,
        min_order_amount: input.min_order_amount,
        starts_at: input.starts_at,
        ends_at: input.ends_at,
        client_id: None,
    })?;
    template.code = prefix;
    Ok((template, ids))
}

/// `POST /coupons/campaigns`: all the coupons are created, or none (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/coupons/campaigns",
        tag = "Coupons",
        request_body = CampaignInput,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created coupons", body = Campaign),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "A code is already used: change the prefix"),
            (status = 422, description = "Invalid field, or unknown client"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_campaign(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(input): Json<CampaignInput>,
) -> Result<(StatusCode, Json<Campaign>), StatusCode> {
    user.require(Role::Admin)?;
    let (template, ids) = prepare(input)?;

    let coupons: Vec<Coupon> = campaign_repository::insert_all(&pool, &template, &ids)
        .await
        .map_err(save_error)?
        .into_iter()
        .map(|row| Coupon::new(row, true))
        .collect();
    Ok((
        StatusCode::CREATED,
        Json(Campaign {
            created: coupons.len(),
            coupons,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, Utc};

    use super::*;

    fn input(client_ids: Vec<i64>, code_prefix: &str) -> CampaignInput {
        CampaignInput {
            client_ids,
            code_prefix: code_prefix.into(),
            discount_percent: 10.into(),
            min_order_amount: 0.into(),
            starts_at: Utc::now(),
            ends_at: Utc::now() + Duration::days(7),
        }
    }

    #[test]
    fn keeps_each_client_once() {
        let (template, ids) = prepare(input(vec![7, 3, 7], " retour ")).unwrap();
        assert_eq!((template.code.as_str(), ids), ("RETOUR", vec![3, 7]));
    }

    #[test]
    fn refuses_empty_lists_and_bad_codes() {
        assert!(prepare(input(vec![], "A")).is_err());
        assert!(prepare(input(vec![0, 4], "A")).is_err());
        assert!(prepare(input((1..=501).collect(), "A")).is_err());
        assert!(prepare(input(vec![1], " ")).is_err());
        assert!(prepare(input(vec![1], "A B")).is_err());
        // 30 characters fit with client 1, not with client 100.
        assert!(prepare(input(vec![1], &"A".repeat(30))).is_ok());
        assert!(prepare(input(vec![100], &"A".repeat(30))).is_err());
    }
}

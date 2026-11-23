//! Conditions of use of a coupon.

use axum::http::StatusCode;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection};

use crate::errors::database_error;

/// Public code reserved to the first order.
const WELCOME_CODE: &str = "BIENVENUE";

#[derive(FromRow)]
pub struct Coupon {
    pub id: i64,
    pub discount_percent: Decimal,
}

#[derive(FromRow)]
struct Candidate {
    id: i64,
    code: String,
    discount_percent: Decimal,
    min_order_amount: Decimal,
    running: bool,
    client_id: Option<i64>,
}

/// Returns the coupon if this client can use it on `amount` (after
/// promotions), `422` otherwise. A personal coupon is used only once.
pub async fn check(
    db: &mut PgConnection,
    code: &str,
    client_id: i64,
    amount: Decimal,
) -> Result<Coupon, StatusCode> {
    // Locked so that two orders cannot both use a personal coupon.
    let coupon: Candidate = sqlx::query_as(
        "SELECT id, code, discount_percent, min_order_amount,
                now() BETWEEN starts_at AND ends_at AS running, client_id
            FROM coupons WHERE code = $1 FOR UPDATE",
    )
    .bind(code.trim().to_uppercase())
    .fetch_optional(&mut *db)
    .await
    .map_err(database_error)?
    .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;

    let owned = coupon.client_id.is_none_or(|owner| owner == client_id);
    if !owned || !coupon.running || amount < coupon.min_order_amount {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Cancelled orders give the coupon back.
    let used: bool = if coupon.client_id.is_some() {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM orders WHERE coupon_id = $1 AND status <> 'cancelled')",
        )
        .bind(coupon.id)
        .fetch_one(db)
        .await
        .map_err(database_error)?
    } else if coupon.code == WELCOME_CODE {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM orders WHERE client_id = $1 AND status <> 'cancelled')",
        )
        .bind(client_id)
        .fetch_one(db)
        .await
        .map_err(database_error)?
    } else {
        false
    };

    if used {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(Coupon {
        id: coupon.id,
        discount_percent: coupon.discount_percent,
    })
}

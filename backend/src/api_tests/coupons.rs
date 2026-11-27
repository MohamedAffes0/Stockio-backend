//! Who may use a coupon, and how many times.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use serde_json::{Value, json};

use super::app::run;

fn coupon(code: &str, client_id: Option<i64>) -> Value {
    json!({
        "code": code,
        "discount_percent": "10",
        "starts_at": Utc::now() - Duration::days(1),
        "ends_at": Utc::now() + Duration::days(7),
        "client_id": client_id,
    })
}

#[tokio::test]
async fn a_public_coupon_works_once_per_client() {
    run(|app| async move {
        let admin = app.admin().await;
        let first = app.client("first@test.tn").await;
        let second = app.client("second@test.tn").await;
        let product = app.product(&admin, 10).await;
        let body = Some(coupon("PROMO", None));
        app.expect(StatusCode::CREATED, "POST", "/coupons", &admin, body)
            .await;

        app.add_to_cart(&first, product, 1).await;
        let (status, order) = app.order(&first, Some("promo")).await;
        assert_eq!(status, StatusCode::CREATED, "{order}");
        assert_eq!(order["discount_total"], "1.000");

        app.add_to_cart(&first, product, 1).await;
        let again = app.order(&first, Some("PROMO")).await.0;
        assert_eq!(again, StatusCode::UNPROCESSABLE_ENTITY);

        app.add_to_cart(&second, product, 1).await;
        let other = app.order(&second, Some("PROMO")).await.0;
        assert_eq!(other, StatusCode::CREATED);

        // A cancelled order gives the coupon back.
        let cancel = format!("/orders/{}/cancel", order["id"]);
        app.expect(StatusCode::OK, "POST", &cancel, &first, None)
            .await;
        let retry = app.order(&first, Some("PROMO")).await.0;
        assert_eq!(retry, StatusCode::CREATED);
    })
    .await;
}

#[tokio::test]
async fn a_personal_coupon_belongs_to_its_owner() {
    run(|app| async move {
        let admin = app.admin().await;
        let owner = app.client("owner@test.tn").await;
        let other = app.client("other@test.tn").await;
        let product = app.product(&admin, 10).await;
        let owner_id = app.user_id(&owner).await;
        let body = Some(coupon("PERSO", Some(owner_id)));
        app.expect(StatusCode::CREATED, "POST", "/coupons", &admin, body)
            .await;

        let seen = app
            .expect(StatusCode::OK, "GET", "/coupons", &other, None)
            .await;
        assert_eq!(seen["total"], 0);
        app.add_to_cart(&other, product, 1).await;
        let stolen = app.order(&other, Some("PERSO")).await.0;
        assert_eq!(stolen, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(app.stock(product).await, 10);

        app.add_to_cart(&owner, product, 1).await;
        let used = app.order(&owner, Some("PERSO")).await.0;
        assert_eq!(used, StatusCode::CREATED);
    })
    .await;
}

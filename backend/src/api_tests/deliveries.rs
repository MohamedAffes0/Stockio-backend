//! A delivery drives its order, and only its carrier moves it.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use serde_json::json;

use super::app::{PASSWORD, TestApp, run};

/// Creates a carrier; returns its id and token.
async fn carrier(app: &TestApp, admin: &str, email: &str) -> (i64, String) {
    let body = json!({"email": email, "password": PASSWORD, "role": "carrier",
        "full_name": "Carrier",
        "carrier": {"company_name": "Express", "vehicle_type": "moto"}});
    let user = app
        .expect(StatusCode::CREATED, "POST", "/users", admin, Some(body))
        .await;
    (user["id"].as_i64().unwrap(), app.login(email).await)
}

#[tokio::test]
async fn a_delivery_moves_its_order_to_delivered_and_paid() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let (carrier_id, driver) = carrier(&app, &admin, "driver@test.tn").await;
        let (_, stranger) = carrier(&app, &admin, "stranger@test.tn").await;
        let product = app.product(&admin, 5).await;
        app.add_to_cart(&client, product, 1).await;
        let order = app.order(&client, None).await.1["id"].clone();

        let plan = json!({"order_id": order, "carrier_id": carrier_id,
            "promised_at": Utc::now() + Duration::days(2)});
        // Not before the order is confirmed.
        app.expect(
            StatusCode::CONFLICT,
            "POST",
            "/deliveries",
            &admin,
            Some(plan.clone()),
        )
        .await;
        let order_status = format!("/orders/{order}/status");
        let confirmed = Some(json!({"status": "confirmed"}));
        app.expect(StatusCode::OK, "PUT", &order_status, &admin, confirmed)
            .await;
        let delivery = app
            .expect(
                StatusCode::CREATED,
                "POST",
                "/deliveries",
                &admin,
                Some(plan),
            )
            .await;
        let progress = format!("/deliveries/{}/status", delivery["id"]);
        let step = |status: &str| Some(json!({"status": status}));

        app.expect(
            StatusCode::NOT_FOUND,
            "PUT",
            &progress,
            &stranger,
            step("in_transit"),
        )
        .await;
        app.expect(
            StatusCode::FORBIDDEN,
            "PUT",
            &progress,
            &client,
            step("in_transit"),
        )
        .await;
        app.expect(
            StatusCode::CONFLICT,
            "PUT",
            &progress,
            &driver,
            step("delivered"),
        )
        .await;
        // The ML service is unreachable here: the departure still works.
        app.expect(
            StatusCode::OK,
            "PUT",
            &progress,
            &driver,
            step("in_transit"),
        )
        .await;
        // The order now follows the delivery only.
        app.expect(
            StatusCode::CONFLICT,
            "PUT",
            &order_status,
            &admin,
            step("delivered"),
        )
        .await;
        app.expect(StatusCode::OK, "PUT", &progress, &driver, step("delivered"))
            .await;

        let path = format!("/orders/{order}");
        let seen = app
            .expect(StatusCode::OK, "GET", &path, &client, None)
            .await;
        assert_eq!(seen["status"], "delivered");
        assert!(seen["paid_at"].is_string());
        assert_eq!(seen["delivery"]["id"], delivery["id"]);
        assert_eq!(seen["delivery"]["carrier_company"], "Express");
        assert_eq!(seen["delivery"]["status"], "delivered");
        let payment: String =
            sqlx::query_scalar("SELECT status FROM transactions WHERE order_id = $1")
                .bind(order.as_i64().unwrap())
                .fetch_one(&app.pool)
                .await
                .unwrap();
        assert_eq!(payment, "paid");
    })
    .await;
}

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

#[tokio::test]
async fn an_admin_follows_the_deliveries_by_tab() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let (carrier_id, _) = carrier(&app, &admin, "driver@test.tn").await;
        let product = app.product(&admin, 10).await;
        let mut orders = Vec::new();
        for _ in 0..3 {
            app.add_to_cart(&client, product, 1).await;
            let order = app.order(&client, None).await.1["id"].clone();
            let path = format!("/orders/{order}/status");
            let confirmed = Some(json!({"status": "confirmed"}));
            app.expect(StatusCode::OK, "PUT", &path, &admin, confirmed)
                .await;
            orders.push(order);
        }
        // The first one is promised later than the second one.
        let mut ids = Vec::new();
        for (order, days) in orders.iter().zip([3, 1]) {
            let plan = json!({"order_id": order, "carrier_id": carrier_id,
                "promised_at": Utc::now() + Duration::days(days)});
            let delivery = app
                .expect(
                    StatusCode::CREATED,
                    "POST",
                    "/deliveries",
                    &admin,
                    Some(plan),
                )
                .await;
            ids.push(delivery["id"].as_i64().unwrap());
        }
        let get = async |path: &str| app.expect(StatusCode::OK, "GET", path, &admin, None).await;

        let waiting = get("/orders?to_assign=true").await;
        assert_eq!(waiting["total"], 1);
        assert_eq!(waiting["items"][0]["id"], orders[2]);
        let carriers = get("/carriers").await;
        assert_eq!(carriers[0]["deliveries_in_progress"], 2);

        let progress = get("/deliveries?state=in_progress").await;
        assert_eq!(progress["items"][0]["id"], ids[1]);
        assert_eq!(progress["items"][0]["delay_alert"], false);
        // An alert puts its delivery first.
        sqlx::query(
            "INSERT INTO alerts (alert_type, entity_type, entity_id, severity, message)
                VALUES ('delivery_delay_risk', 'delivery', $1, 'warning', 'Late')",
        )
        .bind(ids[0])
        .execute(&app.pool)
        .await
        .unwrap();
        let progress = get("/deliveries?state=in_progress").await;
        assert_eq!(progress["items"][0]["id"], ids[0]);
        assert_eq!(progress["items"][0]["delay_alert"], true);
        // Not told to the client: alerts are for admins.
        let path = format!("/deliveries/{}", ids[0]);
        let seen = app
            .expect(StatusCode::OK, "GET", &path, &client, None)
            .await;
        assert_eq!(seen["delay_alert"], false);

        for status in ["in_transit", "delivered"] {
            let path = format!("/deliveries/{}/status", ids[0]);
            let body = Some(json!({"status": status}));
            app.expect(StatusCode::OK, "PUT", &path, &admin, body).await;
        }
        let today = get("/deliveries?state=delivered_today").await;
        assert_eq!(today["total"], 1);
        assert_eq!(today["items"][0]["id"], ids[0]);
        let finished = get("/deliveries?state=finished").await;
        assert_eq!(finished["total"], 1);
        assert_eq!(finished["items"][0]["id"], ids[0]);
        assert!(finished["items"][0]["finished_at"].is_string());
        assert!(finished["items"][0]["order_total"].is_string());
        // Still on its way: no end.
        let open = get(&format!("/deliveries/{}", ids[1])).await;
        assert!(open["finished_at"].is_null());
        let counts = get("/deliveries/counts").await;
        assert_eq!(
            counts,
            json!({"in_progress": 1, "to_assign": 1, "delivered_today": 1, "failed": 0})
        );

        app.expect(
            StatusCode::FORBIDDEN,
            "GET",
            "/deliveries/counts",
            &client,
            None,
        )
        .await;
    })
    .await;
}

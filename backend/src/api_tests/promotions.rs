//! The admin view of the promotions: states, counts and the product shown.

use axum::http::StatusCode;
use chrono::{DateTime, Duration, Utc};
use serde_json::json;

use super::app::{TestApp, run};

async fn promote(app: &TestApp, admin: &str, product: i64, from: i64, to: i64) {
    let day = |days: i64| -> DateTime<Utc> { Utc::now() + Duration::days(days) };
    let body = json!({
        "product_id": product,
        "discount_percent": "20",
        "starts_at": day(from),
        "ends_at": day(to),
    });
    app.expect(
        StatusCode::CREATED,
        "POST",
        "/promotions",
        admin,
        Some(body),
    )
    .await;
}

#[tokio::test]
async fn an_admin_sorts_the_promotions_by_state() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let product = app.product(&admin, 10).await;
        promote(&app, &admin, product, -10, -5).await;
        promote(&app, &admin, product, -1, 5).await;
        promote(&app, &admin, product, -1, 6).await;
        promote(&app, &admin, product, 3, 8).await;

        let counts = app
            .expect(StatusCode::OK, "GET", "/promotions/counts", &admin, None)
            .await;
        assert_eq!(counts, json!({"running": 2, "scheduled": 1, "ended": 1}));
        let (status, _) = app
            .call("GET", "/promotions/counts", Some(&client), None)
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        for (state, expected) in [("running", 2), ("scheduled", 1), ("ended", 1)] {
            let path = format!("/promotions?state={state}");
            let list = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
            assert_eq!(list["total"], expected, "{state}");
            assert_eq!(list["items"].as_array().map(Vec::len), Some(expected));
        }
        let list = app
            .expect(StatusCode::OK, "GET", "/promotions", &admin, None)
            .await;
        assert_eq!(list["total"], 4);
        assert_eq!(
            list["items"][0]["product_sku"].as_str().map(str::len),
            Some(32)
        );

        // Visitors only see the running ones, whatever they ask.
        let (status, list) = app.call("GET", "/promotions?state=ended", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(list["total"], 2);
    })
    .await;
}

//! Figures of the dashboard.

use axum::http::StatusCode;
use serde_json::json;

use super::app::run;

#[tokio::test]
async fn the_overview_tells_the_pending_orders_from_the_ones_to_process() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let product = app.product(&admin, 5).await;
        let mut orders = Vec::new();
        for _ in 0..2 {
            app.add_to_cart(&client, product, 1).await;
            let (status, order) = app.order(&client, None).await;
            assert_eq!(status, StatusCode::CREATED, "{order}");
            orders.push(order["id"].clone());
        }
        let status = format!("/orders/{}/status", orders[0]);
        let body = Some(json!({"status": "confirmed"}));
        app.expect(StatusCode::OK, "PUT", &status, &admin, body)
            .await;

        let overview = app
            .expect(StatusCode::OK, "GET", "/stats/overview", &admin, None)
            .await;
        assert_eq!(overview["current"]["pending_orders"], 1);
        assert_eq!(overview["current"]["orders_to_process"], 2);
    })
    .await;
}

//! Forecasts are listed in the requested order.

use axum::http::StatusCode;
use serde_json::Value;

use super::app::run;

fn ids(list: &Value) -> Vec<i64> {
    let items = list["items"].as_array().expect("no items");
    items
        .iter()
        .filter_map(|item| item["product_id"].as_i64())
        .collect()
}

#[tokio::test]
async fn forecasts_are_sorted_by_cover_or_demand() {
    run(|app| async move {
        let admin = app.admin().await;
        // 10 days of cover for a demand of 1, 5 days for a demand of 4, and
        // no demand at all.
        let slow = app.product(&admin, 10).await;
        let fast = app.product(&admin, 20).await;
        let idle = app.product(&admin, 3).await;
        for (product, quantity) in [(slow, 1.0_f32), (fast, 4.0), (idle, 0.0)] {
            sqlx::query(
                "INSERT INTO demand_forecasts
                        (product_id, target_date, predicted_qty, model_version)
                    VALUES ($1, CURRENT_DATE, $2, 'test')",
            )
            .bind(product)
            .bind(quantity)
            .execute(&app.pool)
            .await
            .expect("cannot add the forecast");
        }

        for (query, expected) in [
            ("", [fast, slow, idle]),
            ("?sort=cover_desc", [slow, fast, idle]),
            ("?sort=demand_desc", [fast, slow, idle]),
        ] {
            let path = format!("/forecasts{query}");
            let list = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
            assert_eq!(ids(&list), expected, "{query}: {list}");
            assert_eq!(list["model_version"], "test");
        }
        app.expect(
            StatusCode::BAD_REQUEST,
            "GET",
            "/forecasts?sort=name",
            &admin,
            None,
        )
        .await;
    })
    .await;
}

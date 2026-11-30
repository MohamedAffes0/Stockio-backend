//! Stock protection and visibility of inactive products.

use axum::http::StatusCode;
use serde_json::json;

use super::app::{product_body, run};

#[tokio::test]
async fn only_the_stock_route_changes_the_stock() {
    run(|app| async move {
        let admin = app.admin().await;
        let product = app.product(&admin, 10).await;
        let path = format!("/products/{product}");
        let current = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;

        let mut body = product_body("NEW-SKU", &current["category_id"], true);
        body["stock_quantity"] = json!(99);
        app.expect(
            StatusCode::UNPROCESSABLE_ENTITY,
            "PUT",
            &path,
            &admin,
            Some(body.clone()),
        )
        .await;
        body.as_object_mut().unwrap().remove("stock_quantity");
        app.expect(StatusCode::OK, "PUT", &path, &admin, Some(body))
            .await;
        assert_eq!(app.stock(product).await, 10);

        let stock = format!("{path}/stock");
        let change = |units: i32| Some(json!({"change": units}));
        app.expect(StatusCode::OK, "POST", &stock, &admin, change(5))
            .await;
        app.expect(StatusCode::CONFLICT, "POST", &stock, &admin, change(-16))
            .await;
        assert_eq!(app.stock(product).await, 15);
    })
    .await;
}

#[tokio::test]
async fn an_inactive_product_is_only_visible_to_admins() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let product = app.product(&admin, 10).await;
        let path = format!("/products/{product}");
        let current = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
        let body = product_body("HIDDEN", &current["category_id"], false);
        app.expect(StatusCode::OK, "PUT", &path, &admin, Some(body))
            .await;

        for hidden in [path.clone(), format!("{path}/images")] {
            let (status, _) = app.call("GET", &hidden, None, None).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "visitor GET {hidden}");
            app.expect(StatusCode::NOT_FOUND, "GET", &hidden, &client, None)
                .await;
            app.expect(StatusCode::OK, "GET", &hidden, &admin, None)
                .await;
        }
    })
    .await;
}

#[tokio::test]
async fn admins_filter_and_count_the_products_by_state() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let empty = app.product(&admin, 0).await;
        let plenty = app.product(&admin, 100).await;
        // `product_body` sets no promotion; the reorder point comes from it.
        sqlx::query("UPDATE products SET reorder_point = 100 WHERE id = $1")
            .bind(plenty)
            .execute(&app.pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO demand_forecasts (product_id, target_date, predicted_qty, model_version)
                VALUES ($1, CURRENT_DATE, 20, 'test'), ($1, CURRENT_DATE + 1, 30, 'test')",
        )
        .bind(plenty)
        .execute(&app.pool)
        .await
        .unwrap();

        let counts = app
            .expect(StatusCode::OK, "GET", "/products/counts", &admin, None)
            .await;
        assert_eq!(
            counts,
            json!({"all": 2, "out_of_stock": 1, "low_stock": 1, "on_promotion": 0, "inactive": 0})
        );
        for (state, ids) in [
            ("out_of_stock", vec![empty]),
            ("low_stock", vec![plenty]),
            ("on_promotion", vec![]),
            ("inactive", vec![]),
        ] {
            let path = format!("/products?state={state}");
            let list = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
            let got: Vec<i64> = list["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["id"].as_i64().unwrap())
                .collect();
            assert_eq!(got, ids, "{state}");
            assert_eq!(list["total"], ids.len());
        }

        let list = app
            .expect(StatusCode::OK, "GET", "/products", &admin, None)
            .await;
        // 100 units for 25 a day; no forecast for the other one.
        assert_eq!(list["items"][1]["cover_days"], 4.0);
        assert!(list["items"][0]["cover_days"].is_null());
        let public = app
            .expect(StatusCode::OK, "GET", "/products", &client, None)
            .await;
        assert!(public["items"][1].get("cover_days").is_none());

        for path in ["/products?state=low_stock", "/products/counts"] {
            let (status, _) = app.call("GET", path, None, None).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "visitor GET {path}");
            app.expect(StatusCode::FORBIDDEN, "GET", path, &client, None)
                .await;
        }
    })
    .await;
}

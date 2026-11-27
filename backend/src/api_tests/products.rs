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

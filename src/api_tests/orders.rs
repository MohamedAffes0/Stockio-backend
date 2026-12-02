//! Cart, checkout, stock and cancellation.

use axum::http::StatusCode;
use serde_json::json;

use super::app::run;

#[tokio::test]
async fn an_order_takes_the_stock_and_a_cancellation_gives_it_back() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let product = app.product(&admin, 5).await;
        app.add_to_cart(&client, product, 3).await;

        let (status, order) = app.order(&client, None).await;
        assert_eq!(status, StatusCode::CREATED, "{order}");
        assert_eq!(order["subtotal"], "30.000");
        assert_eq!(order["total"], "37.000");
        assert_eq!(order["client_email"], "client@test.tn");
        // A zero read from the database loses its decimals.
        assert_eq!(order["discount_total"], "0");
        assert_eq!(order["promo_discount"], "0");
        assert_eq!(order["coupon_discount"], "0");
        assert!(order["paid_at"].is_null() && order["delivery"].is_null());
        let line = &order["items"][0];
        assert!(line["sku"].is_string() && line["image"].is_null());
        assert_eq!(line["line_total"], "30.000");
        assert!(line["promo_percent"].is_null());
        assert_eq!(app.stock(product).await, 2);
        // The cart has been emptied.
        assert_eq!(app.order(&client, None).await.0, StatusCode::CONFLICT);

        let cancel = format!("/orders/{}/cancel", order["id"]);
        app.expect(StatusCode::OK, "POST", &cancel, &client, None)
            .await;
        assert_eq!(app.stock(product).await, 5);
        app.expect(StatusCode::CONFLICT, "POST", &cancel, &client, None)
            .await;
        assert_eq!(app.stock(product).await, 5);
    })
    .await;
}

#[tokio::test]
async fn the_last_units_cannot_be_sold_twice() {
    run(|app| async move {
        let admin = app.admin().await;
        let first = app.client("first@test.tn").await;
        let second = app.client("second@test.tn").await;
        let product = app.product(&admin, 2).await;

        let path = format!("/cart/items/{product}");
        app.expect(
            StatusCode::CONFLICT,
            "PUT",
            &path,
            &first,
            Some(json!({"quantity": 3})),
        )
        .await;
        app.add_to_cart(&first, product, 2).await;
        app.add_to_cart(&second, product, 2).await;

        // At the same time: only one can win.
        let (a, b) = tokio::join!(app.order(&first, None), app.order(&second, None));
        let mut statuses = [a.0, b.0];
        statuses.sort();
        assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);
        assert_eq!(app.stock(product).await, 0);
    })
    .await;
}

#[tokio::test]
async fn a_client_only_sees_their_own_orders() {
    run(|app| async move {
        let admin = app.admin().await;
        let owner = app.client("owner@test.tn").await;
        let other = app.client("other@test.tn").await;
        let product = app.product(&admin, 5).await;
        app.add_to_cart(&owner, product, 1).await;
        let order = app.order(&owner, None).await.1;

        let path = format!("/orders/{}", order["id"]);
        app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
        app.expect(StatusCode::NOT_FOUND, "GET", &path, &other, None)
            .await;
        let cancel = format!("{path}/cancel");
        app.expect(StatusCode::NOT_FOUND, "POST", &cancel, &other, None)
            .await;
    })
    .await;
}

#[tokio::test]
async fn anyone_reads_the_shipping_terms() {
    run(|app| async move {
        let (status, terms) = app.call("GET", "/shipping", None, None).await;
        assert_eq!(status, StatusCode::OK);
        // The defaults, without the environment variables.
        assert_eq!(terms, json!({"fee": "7.000", "free_threshold": "150.000"}));
    })
    .await;
}

#[tokio::test]
async fn an_admin_counts_the_orders() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        let product = app.product(&admin, 10).await;
        app.add_to_cart(&client, product, 3).await;
        let order = app.order(&client, None).await.1;
        assert_eq!(order["client_name"], "Client");
        assert_eq!(order["item_count"], 3);
        app.add_to_cart(&client, product, 1).await;
        let cancelled = app.order(&client, None).await.1;
        let path = format!("/orders/{}/cancel", cancelled["id"]);
        app.expect(StatusCode::OK, "POST", &path, &client, None)
            .await;

        let counts = app
            .expect(StatusCode::OK, "GET", "/orders/counts", &admin, None)
            .await;
        assert_eq!(counts["all"], 2);
        assert_eq!(counts["pending"], 1);
        assert_eq!(counts["cancelled"], 1);
        assert_eq!(counts["delivered"], 0);

        for path in ["/orders/counts"] {
            app.expect(StatusCode::FORBIDDEN, "GET", path, &client, None)
                .await;
            assert_eq!(
                app.call("GET", path, None, None).await.0,
                StatusCode::UNAUTHORIZED
            );
        }
    })
    .await;
}

//! Alerts come with what is needed to act on them.

use axum::http::StatusCode;

use super::app::run;

#[tokio::test]
async fn a_stock_alert_describes_its_product_and_closes_once() {
    run(|app| async move {
        let admin = app.admin().await;
        let product = app.product(&admin, 4).await;
        sqlx::query(
            "INSERT INTO demand_forecasts (product_id, target_date, predicted_qty, model_version)
                VALUES ($1, CURRENT_DATE, 1, 'test'), ($1, CURRENT_DATE + 1, 3, 'test')",
        )
        .bind(product)
        .execute(&app.pool)
        .await
        .expect("cannot add the forecasts");
        let alert: i64 = sqlx::query_scalar(
            "INSERT INTO alerts (alert_type, entity_type, entity_id, severity, message)
                VALUES ('stockout_risk', 'product', $1, 'warning', 'Couverture') RETURNING id",
        )
        .bind(product)
        .fetch_one(&app.pool)
        .await
        .expect("cannot add the alert");

        let list = app
            .expect(StatusCode::OK, "GET", "/alerts", &admin, None)
            .await;
        let subject = &list["items"][0]["product"];
        assert_eq!(subject["stock_quantity"], 4, "{list}");
        assert_eq!(subject["mean_daily"], 2.0);
        assert_eq!(subject["cover_days"], 2.0);
        // (3 days of delay + 14) x 2 - 4 in stock.
        assert_eq!(subject["suggested_quantity"], 30);
        assert!(list["items"][0]["delivery"].is_null());

        for (id, total) in [(product, 1), (product + 1, 0)] {
            let path = format!("/alerts?product_id={id}");
            let found = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
            assert_eq!(found["total"], total, "{path}");
        }

        let resolve = format!("/alerts/{alert}/resolve");
        let resolved = app
            .expect(StatusCode::OK, "PUT", &resolve, &admin, None)
            .await;
        assert_eq!(resolved["product"]["sku"], subject["sku"]);
        app.expect(StatusCode::CONFLICT, "PUT", &resolve, &admin, None)
            .await;
    })
    .await;
}

//! Ratings of a product.

use serde_json::json;

use super::app::run;

#[tokio::test]
async fn reviews_count_each_rating_and_return_ones_own() {
    run(|app| async move {
        let admin = app.admin().await;
        let product = app.product(&admin, 5).await;
        let path = format!("/products/{product}/reviews");
        let (_, empty) = app.call("GET", &path, None, None).await;
        assert_eq!(empty["distribution"], json!([0, 0, 0, 0, 0]));

        for (email, rating) in [("a@test.tn", 5), ("b@test.tn", 5), ("c@test.tn", 2)] {
            let client = app.client(email).await;
            sqlx::query(
                "INSERT INTO reviews (client_id, product_id, rating, created_at)
                    VALUES ($1, $2, $3, now())",
            )
            .bind(app.user_id(&client).await)
            .bind(product)
            .bind(rating)
            .execute(&app.pool)
            .await
            .unwrap();
        }

        let (_, reviews) = app.call("GET", &path, None, None).await;
        assert_eq!(reviews["total"], 3);
        assert_eq!(reviews["distribution"], json!([0, 1, 0, 0, 2]));
        assert_eq!(reviews["own_rating"], json!(null));

        // Only the author's own rating comes back to them.
        for (email, expected) in [("c@test.tn", json!(2)), ("a@test.tn", json!(5))] {
            let client = app.login(email).await;
            let (_, own) = app.call("GET", &path, Some(&client), None).await;
            assert_eq!(own["own_rating"], expected, "{email}");
        }
        let (_, other) = app.call("GET", &path, Some(&admin), None).await;
        assert_eq!(other["own_rating"], json!(null));
    })
    .await;
}

//! Access rights and login limit.

use axum::http::StatusCode;
use serde_json::json;

use super::app::{PASSWORD, run};

#[tokio::test]
async fn admin_routes_are_closed_to_others() {
    run(|app| async move {
        let client = app.client("client@test.tn").await;
        for path in [
            "/users",
            "/alerts",
            "/forecasts",
            "/stats/overview",
            "/carriers",
        ] {
            let (status, _) = app.call("GET", path, None, None).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "anonymous GET {path}");
            app.expect(StatusCode::FORBIDDEN, "GET", path, &client, None)
                .await;
        }
        let (status, _) = app.call("GET", "/cart", Some("not-a-token"), None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    })
    .await;
}

#[tokio::test]
async fn registration_cannot_create_an_admin() {
    run(|app| async move {
        let body = json!({"email": "x@test.tn", "password": PASSWORD, "full_name": "X",
            "role": "admin"});
        app.call("POST", "/auth/register", None, Some(body)).await;
        let admins: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
            .fetch_one(&app.pool)
            .await
            .unwrap();
        assert_eq!(admins, 0);
    })
    .await;
}

#[tokio::test]
async fn five_failed_logins_block_the_email() {
    run(|app| async move {
        app.client("client@test.tn").await;
        let wrong = json!({"email": "client@test.tn", "password": "wrong-password"});
        for _ in 0..5 {
            let (status, _) = app
                .call("POST", "/auth/login", None, Some(wrong.clone()))
                .await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let right = json!({"email": "client@test.tn", "password": PASSWORD});
        let (status, _) = app.call("POST", "/auth/login", None, Some(right)).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}

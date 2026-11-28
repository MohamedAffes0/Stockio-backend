//! The optional icon of a category.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::app::run;

#[tokio::test]
async fn an_admin_chooses_the_icon_of_a_category() {
    run(|app| async move {
        let admin = app.admin().await;
        let body = Some(json!({"name": "boissons", "icon": "cup-soda"}));
        let created = app
            .expect(StatusCode::CREATED, "POST", "/categories", &admin, body)
            .await;
        assert_eq!(created["icon"], "cup-soda");
        let path = format!("/categories/{}", created["id"]);

        for icon in ["", "Cup Soda", "<svg>", &"a".repeat(33)] {
            let body = Some(json!({"name": "boissons", "icon": icon}));
            app.expect(StatusCode::UNPROCESSABLE_ENTITY, "PUT", &path, &admin, body)
                .await;
        }
        let saved = app.expect(StatusCode::OK, "GET", &path, &admin, None).await;
        assert_eq!(saved["icon"], "cup-soda");

        // `PUT` replaces the category: without an icon, it is cleared.
        let body = Some(json!({"name": "boissons"}));
        let updated = app.expect(StatusCode::OK, "PUT", &path, &admin, body).await;
        assert_eq!(updated["icon"], Value::Null);
    })
    .await;
}

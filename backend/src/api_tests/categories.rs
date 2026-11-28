//! The icon an admin uploads with a category.

use axum::http::StatusCode;
use serde_json::Value;

use super::app::{TestApp, run};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg"><path d="M2 2h20"/></svg>"#;

/// Whether the file behind an icon URL is on disk.
fn stored(app: &TestApp, icon: &Value) -> bool {
    let url = icon.as_str().expect("no icon");
    let file = url.strip_prefix("/uploads/").expect("not an upload");
    app.uploads.join(file).exists()
}

#[tokio::test]
async fn an_admin_uploads_the_icon_of_a_category() {
    run(|app| async move {
        let admin = app.admin().await;
        let (status, created) = app
            .send_category("POST", "/categories", &admin, "boissons", Some(ICON))
            .await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        let icon = &created["icon"];
        assert!(icon.as_str().unwrap().starts_with("/uploads/categories/"));
        assert!(stored(&app, icon));
        let path = format!("/categories/{}", created["id"]);

        // Renaming without a file keeps the icon.
        let (status, renamed) = app.send_category("PUT", &path, &admin, "jus", None).await;
        assert_eq!(status, StatusCode::OK, "{renamed}");
        assert_eq!(&renamed["icon"], icon);

        // A new file replaces the former one.
        let (status, replaced) = app
            .send_category("PUT", &path, &admin, "jus", Some(ICON))
            .await;
        assert_eq!(status, StatusCode::OK, "{replaced}");
        assert_ne!(&replaced["icon"], icon);
        assert!(stored(&app, &replaced["icon"]));
        assert!(!stored(&app, icon));

        app.expect(StatusCode::NO_CONTENT, "DELETE", &path, &admin, None)
            .await;
        assert!(!stored(&app, &replaced["icon"]));
    })
    .await;
}

#[tokio::test]
async fn refuses_a_file_that_is_not_a_safe_svg() {
    run(|app| async move {
        let admin = app.admin().await;
        for icon in ["not an image", "<svg><script>alert(1)</script></svg>"] {
            let (status, _) = app
                .send_category("POST", "/categories", &admin, "frais", Some(icon))
                .await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{icon}");
        }
        let client = app.client("client@test.tn").await;
        let (status, _) = app
            .send_category("POST", "/categories", &client, "frais", Some(ICON))
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        // A name already used leaves no file behind.
        for expected in [StatusCode::CREATED, StatusCode::CONFLICT] {
            let (status, _) = app
                .send_category("POST", "/categories", &admin, "frais", Some(ICON))
                .await;
            assert_eq!(status, expected);
        }
        let files = std::fs::read_dir(app.uploads.join("categories")).unwrap();
        assert_eq!(files.count(), 1);
    })
    .await;
}

//! The admin searches the carriers and counts them per vehicle.

use axum::http::StatusCode;
use serde_json::json;

use super::app::{PASSWORD, run};

#[tokio::test]
async fn an_admin_searches_the_carriers_and_counts_their_vehicles() {
    run(|app| async move {
        let admin = app.admin().await;
        let client = app.client("client@test.tn").await;
        for (email, name, company, vehicle, zone) in [
            (
                "a@test.tn",
                "Karim Bouzid",
                "Sfax Express",
                "voiture",
                "Sfax",
            ),
            ("b@test.tn", "Mehdi Gharbi", "Rapido 2", "moto", "Gabès"),
            (
                "c@test.tn",
                "Sonia Lahmar",
                "Tunis Express 1",
                "voiture",
                "Ariana",
            ),
        ] {
            let body = json!({"email": email, "password": PASSWORD, "role": "carrier",
                "full_name": name,
                "carrier": {"company_name": company, "vehicle_type": vehicle, "zone": zone}});
            app.expect(StatusCode::CREATED, "POST", "/users", &admin, Some(body))
                .await;
        }
        let get = async |path: &str| app.expect(StatusCode::OK, "GET", path, &admin, None).await;
        let names = |list: &serde_json::Value| -> Vec<String> {
            list.as_array()
                .unwrap()
                .iter()
                .map(|carrier| carrier["full_name"].as_str().unwrap().to_owned())
                .collect()
        };

        assert_eq!(names(&get("/carriers").await).len(), 3);
        assert_eq!(
            names(&get("/carriers?vehicle_type=voiture").await),
            ["Karim Bouzid", "Sonia Lahmar"]
        );
        // Name, company or zone, whatever the case.
        assert_eq!(names(&get("/carriers?q=gharbi").await), ["Mehdi Gharbi"]);
        assert_eq!(names(&get("/carriers?q=express").await).len(), 2);
        assert_eq!(
            names(&get("/carriers?q=gab%C3%A8s").await),
            ["Mehdi Gharbi"]
        );
        assert_eq!(
            names(&get("/carriers?q=express&vehicle_type=voiture&zone=Sfax").await),
            ["Karim Bouzid"]
        );
        assert_eq!(names(&get("/carriers?q=%25").await).len(), 0);

        let counts = get("/carriers/counts").await;
        assert_eq!(counts["all"], 3);
        assert_eq!(counts["voiture"], 2);
        assert_eq!(counts["moto"], 1);
        assert_eq!(counts["camion"], 0);
        {
            app.expect(
                StatusCode::FORBIDDEN,
                "GET",
                "/carriers/counts",
                &client,
                None,
            )
            .await;
        }
    })
    .await;
}

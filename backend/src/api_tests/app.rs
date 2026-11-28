//! The application served in memory, with the accounts and data tests need.

use std::{env, path::PathBuf, str::FromStr};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use chrono::Duration;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool, postgres::PgConnectOptions};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    auth::{jwt::JwtService, login_limiter::LoginLimiter, password},
    ml::client::MlClient,
    orders::shipping::ShippingRules,
    routes,
    server::{AppState, db},
    storage::local::LocalStorage,
};

pub const PASSWORD: &str = "Password123";

#[derive(Clone)]
pub struct TestApp {
    router: Router,
    pub pool: PgPool,
    /// Upload directory of this test.
    pub uploads: PathBuf,
}

/// Runs `test` on an empty database, dropped afterwards even if the test fails.
pub async fn run<F, Fut>(test: F)
where
    F: FnOnce(TestApp) -> Fut,
    Fut: Future<Output = ()> + Send + 'static,
{
    // Not `DATABASE_URL`: tests must never use the application database by accident.
    let url = env::var("TEST_DATABASE_URL").expect("set TEST_DATABASE_URL to run the API tests");
    let server = PgConnectOptions::from_str(&url).expect("invalid TEST_DATABASE_URL");
    let name = format!("stockio_test_{}", Uuid::new_v4().simple());
    admin_command(&server, format!("CREATE DATABASE {name}")).await;

    let pool = PgPool::connect_with(server.clone().database(&name))
        .await
        .expect("cannot connect to the test database");
    db::run_migrations(&pool).await.expect("migrations failed");
    let uploads = env::temp_dir().join(&name);
    let state = AppState {
        pool: pool.clone(),
        jwt: JwtService::new(
            "test-secret-test-secret-test-secret",
            Duration::hours(1),
            Duration::days(1),
        ),
        storage: LocalStorage::new(uploads.clone()),
        shipping: ShippingRules::from_env().expect("invalid shipping settings"),
        // Nothing listens on port 1: no test reaches a real ML service.
        ml: MlClient::new("http://127.0.0.1:1").expect("cannot build the ML client"),
        login_limiter: LoginLimiter::default(),
    };
    let app = TestApp {
        router: routes::router().with_state(state),
        pool: pool.clone(),
        uploads: uploads.clone(),
    };

    // In a task, so that a failed assertion does not skip the cleanup.
    let result = tokio::spawn(test(app)).await;
    pool.close().await;
    admin_command(&server, format!("DROP DATABASE {name} WITH (FORCE)")).await;
    // Absent when the test uploaded nothing.
    let _ = std::fs::remove_dir_all(&uploads);
    if let Err(error) = result {
        std::panic::resume_unwind(error.into_panic());
    }
}

async fn admin_command(server: &PgConnectOptions, sql: String) {
    let mut connection = PgConnection::connect_with(server)
        .await
        .expect("cannot connect to TEST_DATABASE_URL");
    // The only variable part is a database name generated above.
    sqlx::raw_sql(AssertSqlSafe(sql))
        .execute(&mut connection)
        .await
        .expect("cannot create or drop the test database");
}

impl TestApp {
    /// Status and JSON body (`null` when empty).
    pub async fn call(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };
        self.send(request.expect("invalid request")).await
    }

    async fn send(&self, request: Request<Body>) -> (StatusCode, Value) {
        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("the router never fails");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("unreadable body");
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// Sends the category form: a name and possibly an SVG icon.
    pub async fn send_category(
        &self,
        method: &str,
        path: &str,
        token: &str,
        name: &str,
        icon: Option<&str>,
    ) -> (StatusCode, Value) {
        const BOUNDARY: &str = "stockio-test";
        let mut body = format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\n{name}\r\n"
        );
        if let Some(icon) = icon {
            body.push_str(&format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"icon\"; \
                    filename=\"icon.svg\"\r\nContent-Type: image/svg+xml\r\n\r\n{icon}\r\n"
            ));
        }
        body.push_str(&format!("--{BOUNDARY}--\r\n"));

        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={BOUNDARY}"),
            )
            .body(Body::from(body));
        self.send(request.expect("invalid request")).await
    }

    /// Calls and checks the status.
    pub async fn expect(
        &self,
        status: StatusCode,
        method: &str,
        path: &str,
        token: &str,
        body: Option<Value>,
    ) -> Value {
        let (got, value) = self.call(method, path, Some(token), body).await;
        assert_eq!(got, status, "{method} {path}: {value}");
        value
    }

    pub async fn login(&self, email: &str) -> String {
        let body = json!({"email": email, "password": PASSWORD});
        let (status, value) = self.call("POST", "/auth/login", None, Some(body)).await;
        assert_eq!(status, StatusCode::OK, "login of {email}");
        value["access_token"].as_str().expect("no token").to_owned()
    }

    /// Registers a client and returns its token.
    pub async fn client(&self, email: &str) -> String {
        let body = json!({"email": email, "password": PASSWORD, "full_name": "Client"});
        let (status, _) = self.call("POST", "/auth/register", None, Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "registration of {email}");
        self.login(email).await
    }

    pub async fn admin(&self) -> String {
        let hash = password::hash(PASSWORD).expect("hashing failed");
        sqlx::query(
            "INSERT INTO users (email, password_hash, role, full_name)
                VALUES ('admin@test.tn', $1, 'admin', 'Admin')",
        )
        .bind(hash)
        .execute(&self.pool)
        .await
        .expect("cannot create the admin");
        self.login("admin@test.tn").await
    }

    pub async fn user_id(&self, token: &str) -> i64 {
        let me = self
            .expect(StatusCode::OK, "GET", "/auth/me", token, None)
            .await;
        me["id"].as_i64().expect("no id")
    }

    /// A product at 10.000 TND in its own category; returns its id.
    pub async fn product(&self, admin: &str, stock: i32) -> i64 {
        let code = Uuid::new_v4().simple().to_string();
        let (status, category) = self
            .send_category("POST", "/categories", admin, &code, None)
            .await;
        assert_eq!(status, StatusCode::CREATED, "category: {category}");
        let mut body = product_body(&code, &category["id"], true);
        body["stock_quantity"] = json!(stock);
        let product = self
            .expect(StatusCode::CREATED, "POST", "/products", admin, Some(body))
            .await;
        product["id"].as_i64().expect("no id")
    }

    pub async fn stock(&self, product_id: i64) -> i32 {
        sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = $1")
            .bind(product_id)
            .fetch_one(&self.pool)
            .await
            .expect("unknown product")
    }

    pub async fn add_to_cart(&self, client: &str, product_id: i64, quantity: i32) {
        let path = format!("/cart/items/{product_id}");
        let body = json!({"quantity": quantity});
        self.expect(StatusCode::OK, "PUT", &path, client, Some(body))
            .await;
    }

    /// Orders the cart, with a coupon or not.
    pub async fn order(&self, client: &str, coupon: Option<&str>) -> (StatusCode, Value) {
        let body = json!({
            "governorate": "Tunis",
            "delivery_address": "1 rue du test",
            "delivery_phone": "20000000",
            "payment_method": "cash_on_delivery",
            "coupon_code": coupon,
        });
        self.call("POST", "/orders", Some(client), Some(body)).await
    }
}

/// Body of a product, without stock.
pub fn product_body(sku: &str, category_id: &Value, is_active: bool) -> Value {
    json!({
        "sku": sku,
        "name": "Produit",
        "category_id": category_id,
        "unit_price": "10",
        "cost_price": "5",
        "is_perishable": false,
        "reorder_point": 1,
        "supplier_lead_days": 3,
        "is_active": is_active,
    })
}

mod alerts;
#[cfg(all(test, feature = "db-tests"))]
mod api_tests;
mod auth;
mod carriers;
mod cart;
mod categories;
mod clients;
mod coupons;
mod deliveries;
mod errors;
mod forecasts;
mod ml;
mod orders;
mod products;
mod promotions;
mod recommendations;
mod reviews;
mod routes;
mod server;
mod stats;
mod storage;
mod users;

use auth::{jwt::JwtService, login_limiter::LoginLimiter};
use ml::client::MlClient;
use orders::shipping::ShippingRules;
use server::{AppState, db, seed};
use storage::local::LocalStorage;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok(); // Load environment variables
    server::init_tracing();

    // Initialize the database connection pool
    let pool = db::init_pool().await?;

    // Create the missing tables
    db::run_migrations(&pool).await?;

    // Create the first admin if none exists
    seed::ensure_first_admin(&pool).await?;

    // Initialize the JWT service
    let jwt = JwtService::from_env()?;

    // Uploaded images are kept on disk
    let storage = LocalStorage::from_env();

    // Shipping fee settings
    let shipping = ShippingRules::from_env()?;

    // Client of the ML service
    let ml = MlClient::from_env()?;

    server::run(AppState {
        pool,
        jwt,
        storage,
        shipping,
        ml,
        // Failed logins, counted in memory
        login_limiter: LoginLimiter::default(),
    })
    .await
}

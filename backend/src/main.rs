mod auth;
mod routes;
mod server;

use auth::jwt::JwtService;
use server::{AppState, db};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok(); // Load environment variables
    server::init_tracing();

    // Initialize the database connection pool
    let pool = db::init_pool().await?;

    // Initialize the JWT service
    let jwt = JwtService::from_env()?;

    server::run(AppState { pool, jwt }).await
}

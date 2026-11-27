pub mod db;
pub mod seed;

use std::env;

use axum::extract::FromRef;
use sqlx::PgPool;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

use crate::{
    auth::{jwt::JwtService, login_limiter::LoginLimiter},
    ml::client::MlClient,
    orders::shipping::ShippingRules,
    routes,
    storage::local::LocalStorage,
};

/// State shared by all route handlers.
#[derive(Clone, FromRef)]
pub struct AppState {
    pub pool: PgPool,
    pub jwt: JwtService,
    pub storage: LocalStorage,
    pub shipping: ShippingRules,
    pub ml: MlClient,
    pub login_limiter: LoginLimiter,
}

/// Sets up logging; `RUST_LOG` overrides the default filter.
pub fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .init();
}

/// Serves the routes on `BIND_ADDR` until Ctrl+C.
pub async fn run(state: AppState) -> anyhow::Result<()> {
    let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());

    let app = routes::router()
        .nest_service("/uploads", ServeDir::new(state.storage.root()))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "failed to listen for Ctrl+C");
    }
}

pub mod db;
pub mod seed;
mod uploads;

use std::env;

use axum::extract::FromRef;
use axum::http::{HeaderValue, Method, header};
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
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
        .nest("/uploads", uploads::router(state.storage.root()))
        .layer(TraceLayer::new_for_http())
        .layer(cors())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

/// Lets the origins of `CORS_ORIGINS` (comma separated, e.g. `https://localhost` for the Android
/// app) call the API from a browser; none is allowed when it is not set.
fn cors() -> CorsLayer {
    let origins: Vec<HeaderValue> = env::var("CORS_ORIGINS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|origin| HeaderValue::from_str(origin.trim()).ok())
        .filter(|origin| !origin.is_empty())
        .collect();
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "failed to listen for Ctrl+C");
    }
}

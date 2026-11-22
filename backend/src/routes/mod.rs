//! Every route of the API is mounted here.

mod health_routes;
mod openapi;

use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{auth::auth_routes, server::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        // API documentation
        .merge(
            SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi::ApiDoc::openapi()),
        )
        // Health
        .route("/health", get(health_routes::health))
        // Authentication
        .route("/auth/login", post(auth_routes::login))
        .route("/auth/refresh", post(auth_routes::refresh_token))
        .route("/auth/logout", post(auth_routes::logout))
        .route("/auth/me", get(auth_routes::get_current_user))
}

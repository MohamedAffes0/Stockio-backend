//! Every route of the API is mounted here.

mod health_routes;
mod openapi;

use axum::{
    Router,
    routing::{get, post, put},
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    auth::{auth_routes, session_routes},
    clients::client_routes,
    server::AppState,
    users::{account_routes, user_routes},
};

pub fn router() -> Router<AppState> {
    Router::new()
        // API documentation
        .merge(
            SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi::ApiDoc::openapi()),
        )
        // Health
        .route("/health", get(health_routes::health))
        // Authentication
        .route("/auth/register", post(auth_routes::register))
        .route("/auth/login", post(auth_routes::login))
        .route("/auth/refresh", post(session_routes::refresh_token))
        .route("/auth/logout", post(session_routes::logout))
        .route("/auth/me", get(session_routes::get_current_user))
        // Client profile
        .route(
            "/clients/me",
            get(client_routes::get_profile).put(client_routes::update_profile),
        )
        // Users
        .route(
            "/users",
            get(user_routes::list_users).post(user_routes::create_user),
        )
        .route(
            "/users/{id}",
            get(user_routes::get_user)
                .put(account_routes::update_user)
                .delete(account_routes::delete_user),
        )
        .route("/users/{id}/password", put(account_routes::change_password))
}

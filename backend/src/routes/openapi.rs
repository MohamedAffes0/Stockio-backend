use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use super::health_routes;
use crate::auth::auth_routes;

/// OpenAPI description of the API: list every documented handler here.
#[derive(OpenApi)]
#[openapi(
    info(title = "Stockio API"),
    paths(
        health_routes::health,
        auth_routes::login,
        auth_routes::refresh_token,
        auth_routes::logout,
        auth_routes::get_current_user,
    ),
    modifiers(&BearerAuth)
)]
pub struct ApiDoc;

/// Declares the `Authorization: Bearer <access_token>` scheme.
struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi
            .components
            .get_or_insert_default()
            .add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
    }
}

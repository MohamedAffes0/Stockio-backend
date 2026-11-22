use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use super::health_routes;
use crate::{
    auth::{auth_routes, session_routes},
    clients::client_routes,
    products::image_routes,
    users::{account_routes, user_routes},
};

/// OpenAPI description of the API: list every documented handler here.
#[derive(OpenApi)]
#[openapi(
    info(title = "Stockio API"),
    paths(
        health_routes::health,
        auth_routes::register,
        auth_routes::login,
        session_routes::refresh_token,
        session_routes::logout,
        session_routes::get_current_user,
        client_routes::get_profile,
        client_routes::update_profile,
        image_routes::list_images,
        image_routes::upload_images,
        image_routes::delete_image,
        user_routes::list_users,
        user_routes::create_user,
        user_routes::get_user,
        account_routes::update_user,
        account_routes::change_password,
        account_routes::delete_user,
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

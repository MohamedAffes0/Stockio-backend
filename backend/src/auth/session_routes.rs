//! Routes used once logged in: token refresh, logout and profile.

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{
    dtos::{RefreshTokenRequest, TokenResponse},
    extractor::AuthenticatedUser,
    jwt::JwtService,
    models::TokenType,
};
use crate::{
    errors::{database_error, internal_error},
    users::{models::UserProfile, repository},
};

/// `POST /auth/refresh`: `{"refresh_token"}` → new access token, or `401`.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/auth/refresh",
        tag = "Authentication",
        request_body = RefreshTokenRequest,
        responses(
            (status = 200, description = "New access token", body = TokenResponse),
            (status = 401, description = "Invalid refresh token or deleted account"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn refresh_token(
    State(pool): State<PgPool>,
    State(jwt): State<JwtService>,
    Json(request): Json<RefreshTokenRequest>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let claims = jwt
        .verify(&request.refresh_token, TokenType::Refresh)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Reload the user: the account may have been deleted or changed role.
    let user = repository::find_profile(&pool, claims.sub)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(Json(TokenResponse {
        access_token: jwt
            .generate(user.id, user.role, TokenType::Access)
            .map_err(internal_error)?,
        refresh_token: request.refresh_token,
    }))
}

/// `POST /auth/logout`: JWTs are stateless, the client deletes its tokens.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/auth/logout",
        tag = "Authentication",
        security(("bearer_auth" = [])),
        responses(
            (status = 204, description = "Logged out"),
            (status = 401, description = "Missing or invalid access token")
        )
    )
)]
pub async fn logout(_user: AuthenticatedUser) -> StatusCode {
    StatusCode::NO_CONTENT
}

/// `GET /auth/me`: profile of the logged-in user.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/auth/me",
        tag = "Authentication",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Profile", body = UserProfile),
            (status = 401, description = "Missing or invalid access token"),
            (status = 404, description = "Account no longer exists"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_current_user(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<UserProfile>, StatusCode> {
    repository::find_profile(&pool, user.user_id)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

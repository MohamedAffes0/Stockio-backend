use std::sync::LazyLock;

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;

use super::{
    jwt::{AuthenticatedUser, JwtService, Role, TokenType},
    password,
};

/// Hash checked when the email is unknown, so that the response time
/// does not reveal which accounts exist.
static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| password::hash("nonexistent-account").expect("Argon2 hashing failed"));

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize, ToSchema)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Serialize, ToSchema)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(FromRow)]
struct Credentials {
    id: i64,
    password_hash: String,
    #[sqlx(try_from = "String")]
    role: Role,
}

#[derive(Serialize, FromRow, ToSchema)]
pub struct UserProfile {
    pub id: i64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    #[sqlx(try_from = "String")]
    pub role: Role,
}

fn internal_error(error: impl std::fmt::Display) -> StatusCode {
    tracing::error!(%error, "authentication error");
    StatusCode::INTERNAL_SERVER_ERROR
}

/// `POST /auth/login`: `{"email", "password"}` → tokens, or `401`.
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Authentication",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Access and refresh tokens", body = TokenResponse),
        (status = 401, description = "Wrong email or password"),
        (status = 500, description = "Internal error")
    )
)]
pub async fn login(
    State(pool): State<PgPool>,
    State(jwt): State<JwtService>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let user = sqlx::query_as::<_, Credentials>(
        "SELECT id, password_hash, role FROM users WHERE email = $1",
    )
    .bind(&request.email)
    .fetch_optional(&pool)
    .await
    .map_err(internal_error)?;

    // Argon2 is CPU-heavy: keep it off the async threads.
    let user = tokio::task::spawn_blocking(move || {
        let stored = user
            .as_ref()
            .map_or(DUMMY_HASH.as_str(), |u| u.password_hash.as_str());
        let valid = password::verify(&request.password, stored);
        user.filter(|_| valid)
    })
    .await
    .map_err(internal_error)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(Json(TokenResponse {
        access_token: jwt
            .generate(user.id, user.role, TokenType::Access)
            .map_err(internal_error)?,
        refresh_token: jwt
            .generate(user.id, user.role, TokenType::Refresh)
            .map_err(internal_error)?,
    }))
}

/// `POST /auth/refresh`: `{"refresh_token"}` → new access token, or `401`.
#[utoipa::path(
    post,
    path = "/auth/refresh",
    tag = "Authentication",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "New access token", body = TokenResponse),
        (status = 401, description = "Invalid refresh token or deleted account"),
        (status = 500, description = "Internal error")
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
    let user = find_profile(&pool, claims.sub)
        .await?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(Json(TokenResponse {
        access_token: jwt
            .generate(user.id, user.role, TokenType::Access)
            .map_err(internal_error)?,
        refresh_token: request.refresh_token,
    }))
}

/// `POST /auth/logout`: JWTs are stateless, the client deletes its tokens.
#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "Authentication",
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Logged out"),
        (status = 401, description = "Missing or invalid access token")
    )
)]
pub async fn logout(_user: AuthenticatedUser) -> StatusCode {
    StatusCode::NO_CONTENT
}

/// `GET /auth/me`: profile of the logged-in user.
#[utoipa::path(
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
)]
pub async fn get_current_user(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<UserProfile>, StatusCode> {
    find_profile(&pool, user.user_id)
        .await?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn find_profile(pool: &PgPool, id: i64) -> Result<Option<UserProfile>, StatusCode> {
    sqlx::query_as::<_, UserProfile>(
        "SELECT id, email, full_name, phone, role FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(internal_error)
}

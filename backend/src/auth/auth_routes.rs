//! Registration and login.

use std::sync::LazyLock;

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{
    dtos::{LoginRequest, RegisterRequest, TokenResponse},
    jwt::JwtService,
    models::TokenType,
    password,
};
use crate::{
    errors::{database_error, internal_error},
    users::{
        models::Role,
        repository,
        validation::{hash_new_password, required, valid_email},
    },
};

/// Hash checked when the email is unknown, so that the response time
/// does not reveal which accounts exist.
static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| password::hash("nonexistent-account").expect("Argon2 hashing failed"));

/// `POST /auth/login`: `{"email", "password"}` → tokens, or `401`.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/auth/login",
        tag = "Authentication",
        request_body = LoginRequest,
        responses(
            (status = 200, description = "Access and refresh tokens", body = TokenResponse),
            (status = 401, description = "Wrong email or password"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn login(
    State(pool): State<PgPool>,
    State(jwt): State<JwtService>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let user = repository::find_credentials(&pool, &request.email)
        .await
        .map_err(database_error)?;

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

    issue_tokens(&jwt, user.id, user.role).map(Json)
}

/// `POST /auth/register`: creates a client account and logs it in.
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/auth/register",
        tag = "Authentication",
        request_body = RegisterRequest,
        responses(
            (status = 201, description = "Account created, access and refresh tokens", body = TokenResponse),
            (status = 409, description = "Email already used"),
            (status = 422, description = "Invalid or missing field, or password shorter than 8 characters"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn register(
    State(pool): State<PgPool>,
    State(jwt): State<JwtService>,
    Json(request): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<TokenResponse>), StatusCode> {
    let email = valid_email(&request.email)?;
    let full_name = required(&request.full_name)?;
    let hash = hash_new_password(request.password).await?;

    let mut tx = pool.begin().await.map_err(database_error)?;
    let user = repository::insert(
        &mut tx,
        email,
        &hash,
        Role::Client,
        full_name,
        request.phone.as_deref(),
    )
    .await
    .map_err(database_error)?;
    tx.commit().await.map_err(database_error)?;

    let tokens = issue_tokens(&jwt, user.id, user.role)?;
    Ok((StatusCode::CREATED, Json(tokens)))
}

fn issue_tokens(jwt: &JwtService, user_id: i64, role: Role) -> Result<TokenResponse, StatusCode> {
    Ok(TokenResponse {
        access_token: jwt
            .generate(user_id, role, TokenType::Access)
            .map_err(internal_error)?,
        refresh_token: jwt
            .generate(user_id, role, TokenType::Refresh)
            .map_err(internal_error)?,
    })
}

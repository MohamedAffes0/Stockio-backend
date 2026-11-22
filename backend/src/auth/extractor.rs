//! Protects the routes that require an access token.

use axum::{
    extract::{FromRef, FromRequestParts},
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
};

use super::{jwt::JwtService, models::TokenType};
use crate::users::models::Role;

/// User authenticated by an access token: add it to a handler's parameters
/// to protect the route.
#[derive(Debug)]
pub struct AuthenticatedUser {
    pub user_id: i64,
    pub role: Role,
}

impl AuthenticatedUser {
    /// `403` if the user does not have the requested role.
    pub fn require(&self, role: Role) -> Result<(), StatusCode> {
        if self.role == role {
            Ok(())
        } else {
            Err(StatusCode::FORBIDDEN)
        }
    }
}

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    JwtService: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jwt = JwtService::from_ref(state);
        parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .and_then(|token| jwt.verify(token, TokenType::Access))
            .map(|claims| Self {
                user_id: claims.sub,
                role: claims.role,
            })
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

/// Admins can access every account, the others only their own.
pub fn require_self_or_admin(user: &AuthenticatedUser, id: i64) -> Result<(), StatusCode> {
    if user.user_id == id {
        Ok(())
    } else {
        user.require(Role::Admin)
    }
}

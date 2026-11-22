use std::env;

use anyhow::{Context, ensure};
use axum::{
    extract::{FromRef, FromRequestParts},
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, errors::Error,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Values of the `users.role` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Client,
    Carrier,
}

impl TryFrom<String> for Role {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "admin" => Ok(Self::Admin),
            "client" => Ok(Self::Client),
            "carrier" => Ok(Self::Carrier),
            other => Err(format!("unknown role: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    Access,
    Refresh,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// `users.id` of the token owner.
    pub sub: i64,
    pub role: Role,
    pub exp: i64,
    pub iat: i64,
    pub token_type: TokenType,
}

#[derive(Clone)]
pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    access_token_duration: Duration,
    refresh_token_duration: Duration,
}

impl JwtService {
    pub fn new(secret: &str, access_token_duration: Duration, refresh: Duration) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            access_token_duration,
            refresh_token_duration: refresh,
        }
    }

    /// Reads `JWT_SECRET` (required), `ACCESS_TOKEN_EXPIRATION_MINUTES` (60)
    /// and `REFRESH_TOKEN_EXPIRATION_DAYS` (7).
    pub fn from_env() -> anyhow::Result<Self> {
        let secret = env::var("JWT_SECRET").context("JWT_SECRET is not set")?;
        ensure!(
            secret.len() >= 32,
            "JWT_SECRET must be at least 32 characters long"
        );
        let minutes = env::var("ACCESS_TOKEN_EXPIRATION_MINUTES")
            .unwrap_or_else(|_| "60".into())
            .parse()
            .context("invalid ACCESS_TOKEN_EXPIRATION_MINUTES")?;
        let days = env::var("REFRESH_TOKEN_EXPIRATION_DAYS")
            .unwrap_or_else(|_| "7".into())
            .parse()
            .context("invalid REFRESH_TOKEN_EXPIRATION_DAYS")?;
        Ok(Self::new(
            &secret,
            Duration::minutes(minutes),
            Duration::days(days),
        ))
    }

    pub fn generate(
        &self,
        user_id: i64,
        role: Role,
        token_type: TokenType,
    ) -> Result<String, Error> {
        let now = Utc::now();
        let duration = match token_type {
            TokenType::Access => self.access_token_duration,
            TokenType::Refresh => self.refresh_token_duration,
        };
        let claims = Claims {
            sub: user_id,
            role,
            exp: (now + duration).timestamp(),
            iat: now.timestamp(),
            token_type,
        };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding_key)
    }

    /// Checks the signature, expiration and type of the token.
    pub fn verify(&self, token: &str, expected: TokenType) -> Option<Claims> {
        let validation = Validation::new(Algorithm::HS256);
        decode::<Claims>(token, &self.decoding_key, &validation)
            .ok()
            .map(|data| data.claims)
            .filter(|claims| claims.token_type == expected)
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn service(secret: &str, access: Duration) -> JwtService {
        JwtService::new(secret, access, Duration::days(7))
    }

    #[test]
    fn accepte_un_jeton_du_bon_type() {
        let jwt = service("secret-de-test", Duration::minutes(5));
        let token = jwt.generate(42, Role::Carrier, TokenType::Access).unwrap();

        let claims = jwt.verify(&token, TokenType::Access).unwrap();
        assert_eq!((claims.sub, claims.role), (42, Role::Carrier));
        assert!(jwt.verify(&token, TokenType::Refresh).is_none());
    }

    #[test]
    fn refuse_un_jeton_expire_ou_mal_signe() {
        let jwt = service("secret-de-test", Duration::minutes(-5));
        let expired = jwt.generate(1, Role::Admin, TokenType::Access).unwrap();
        assert!(jwt.verify(&expired, TokenType::Access).is_none());

        let other = service("autre-secret", Duration::minutes(5));
        let forged = other.generate(1, Role::Admin, TokenType::Access).unwrap();
        assert!(jwt.verify(&forged, TokenType::Access).is_none());
    }
}

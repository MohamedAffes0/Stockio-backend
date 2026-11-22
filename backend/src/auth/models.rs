//! Content of the tokens and data read to authenticate a user.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::users::models::Role;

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

#[derive(FromRow)]
pub struct Credentials {
    pub id: i64,
    pub password_hash: String,
    #[sqlx(try_from = "String")]
    pub role: Role,
}

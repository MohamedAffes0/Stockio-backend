//! Where and whom to deliver.

use axum::http::StatusCode;
use sqlx::PgConnection;

use super::{checkout_repository as sql, dtos::CreateOrderRequest, shipping::GOVERNORATES};
use crate::errors::database_error;

const MAX_ADDRESS_LENGTH: usize = 300;

pub struct Delivery {
    pub governorate: String,
    pub address: String,
    pub phone: String,
}

/// Completes the request with the client's profile and account; `422` if a
/// value is missing or invalid.
pub async fn resolve(
    db: &mut PgConnection,
    client_id: i64,
    request: &CreateOrderRequest,
) -> Result<Delivery, StatusCode> {
    let invalid = StatusCode::UNPROCESSABLE_ENTITY;

    let governorate = match request.governorate.clone() {
        Some(name) => Some(name),
        None => sql::profile_governorate(db, client_id)
            .await
            .map_err(database_error)?,
    }
    .filter(|name| GOVERNORATES.contains(&name.as_str()))
    .ok_or(invalid)?;

    let address = request.delivery_address.trim();
    if address.is_empty() || address.chars().count() > MAX_ADDRESS_LENGTH {
        return Err(invalid);
    }

    let phone = match request.delivery_phone.clone() {
        Some(phone) => Some(phone),
        None => sql::account_phone(db, client_id)
            .await
            .map_err(database_error)?,
    }
    .ok_or(invalid)?;
    let phone = phone.trim();
    if !valid_phone(phone) {
        return Err(invalid);
    }

    Ok(Delivery {
        governorate,
        address: address.to_owned(),
        phone: phone.to_owned(),
    })
}

/// 8 to 15 digits, possibly with spaces and a leading `+`.
fn valid_phone(phone: &str) -> bool {
    let digits = phone.strip_prefix('+').unwrap_or(phone);
    let count = digits.chars().filter(char::is_ascii_digit).count();
    (8..=15).contains(&count) && digits.chars().all(|c| c.is_ascii_digit() || c == ' ')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_phone_numbers() {
        assert!(valid_phone("20123456") && valid_phone("+216 20 123 456"));
        assert!(!valid_phone("1234567") && !valid_phone("20-123-456"));
        assert!(!valid_phone("abcdefgh") && !valid_phone("1234567890123456"));
    }
}

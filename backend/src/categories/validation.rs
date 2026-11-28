//! Checks applied to the fields of a category.

use axum::http::StatusCode;

const MAX_ICON_LENGTH: usize = 32;

/// Accepts no icon, or a short name such as `cup-soda`.
pub fn icon_name(value: Option<&str>) -> Result<Option<&str>, StatusCode> {
    let valid = |name: &str| {
        !name.is_empty()
            && name.len() <= MAX_ICON_LENGTH
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    };
    match value {
        Some(name) if !valid(name) => Err(StatusCode::UNPROCESSABLE_ENTITY),
        icon => Ok(icon),
    }
}

//! Reads the `multipart/form-data` body of the category routes.

use axum::{body::Bytes, extract::Multipart, http::StatusCode};

use crate::{storage::svg::check_svg, users::validation::required};

pub struct CategoryForm {
    pub name: String,
    /// Content of the SVG file, if one was sent.
    pub icon: Option<Bytes>,
}

/// `422` without a name or with an invalid icon, `413` for a too large one.
pub async fn read_form(mut multipart: Multipart) -> Result<CategoryForm, StatusCode> {
    let mut name = None;
    let mut icon = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| e.status())? {
        match field.name() {
            Some("name") => name = Some(field.text().await.map_err(|e| e.status())?),
            Some("icon") => {
                let data = field.bytes().await.map_err(|e| e.status())?;
                check_svg(&data)?;
                icon = Some(data);
            }
            _ => {}
        }
    }

    let name = required(name.as_deref().unwrap_or_default())?.to_owned();
    Ok(CategoryForm { name, icon })
}

//! Checks of an uploaded SVG icon. It is not a sanitizer: scripts are mainly
//! stopped by the headers of `/uploads` (`server/uploads.rs`).

use axum::http::StatusCode;

pub const MAX_ICON_SIZE: usize = 64 * 1024;

/// `413` above the size limit, `422` if it is not an SVG image or holds a script.
pub fn check_svg(data: &[u8]) -> Result<(), StatusCode> {
    if data.len() > MAX_ICON_SIZE {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let text = std::str::from_utf8(data).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let is_svg = root(text).is_some_and(|root| root.starts_with("<svg"));
    if !is_svg || text.to_ascii_lowercase().contains("<script") {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

/// The document from its root element: the XML declaration and the leading
/// comments are skipped. `None` if one of them is not closed.
fn root(text: &str) -> Option<&str> {
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    loop {
        let end = match rest {
            r if r.starts_with("<?xml") => "?>",
            r if r.starts_with("<!--") => "-->",
            _ => return Some(rest),
        };
        rest = rest.split_once(end)?.1.trim_start();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_svg_images_without_script() {
        let check = |text: &str| check_svg(text.as_bytes()).is_ok();
        assert!(check("<svg viewBox=\"0 0 24 24\"></svg>"));
        assert!(check(
            "<?xml version=\"1.0\"?>\n<!-- license -->\n<svg></svg>"
        ));
        assert!(!check("<html><svg></svg></html>"));
        assert!(!check("<svg><SCRIPT>alert(1)</SCRIPT></svg>"));
        assert!(!check("<!-- <svg></svg>"));
        assert_eq!(
            check_svg(&vec![b' '; MAX_ICON_SIZE + 1]),
            Err(StatusCode::PAYLOAD_TOO_LARGE)
        );
    }
}

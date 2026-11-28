//! The uploaded files, served publicly at `/uploads`.

use std::path::Path;

use axum::{
    Router,
    http::{HeaderValue, header},
    middleware,
    response::Response,
};
use tower_http::services::ServeDir;

pub fn router<S: Clone + Send + Sync + 'static>(root: &Path) -> Router<S> {
    Router::new()
        .fallback_service(ServeDir::new(root))
        .layer(middleware::map_response(isolate))
}

/// A file opened directly runs no script and gets no access to this origin,
/// which matters for SVG icons.
async fn isolate(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; sandbox"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

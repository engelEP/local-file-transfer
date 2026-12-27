use axum::{
    http::{
        StatusCode, Uri,
        header::{CACHE_CONTROL, CONTENT_TYPE},
    },
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

const INDEX_FILE: &str = "index.html";
/// Vite puts a hash in these names, so their content never changes.
const HASHED_ASSETS_PREFIX: &str = "assets/";
const CACHE_FOREVER: &str = "public, max-age=31536000, immutable";
const CACHE_REVALIDATE: &str = "no-cache";
const MISSING_FRONTEND: &str = "The frontend has not been built. Run: pnpm run build:web";

/// Embedded in the binary in release builds; read from disk in debug builds.
#[derive(RustEmbed)]
#[folder = "../web/dist"]
#[allow_missing = true]
struct WebAssets;

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if let Some(response) = asset_response(path) {
        return response;
    }
    if path.starts_with(HASHED_ASSETS_PREFIX) {
        return StatusCode::NOT_FOUND.into_response();
    }
    asset_response(INDEX_FILE)
        .unwrap_or_else(|| (StatusCode::SERVICE_UNAVAILABLE, MISSING_FRONTEND).into_response())
}

fn asset_response(path: &str) -> Option<Response> {
    let asset = WebAssets::get(path)?;
    let cache = if path.starts_with(HASHED_ASSETS_PREFIX) {
        CACHE_FOREVER
    } else {
        CACHE_REVALIDATE
    };
    let content_type = mime_guess::from_path(path).first_or_octet_stream();
    let headers = [(CONTENT_TYPE, content_type.as_ref()), (CACHE_CONTROL, cache)];
    Some((headers, asset.data).into_response())
}

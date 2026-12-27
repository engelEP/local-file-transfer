//! HTTP adapter: turns requests into service calls and results into responses.

use std::sync::Arc;

use axum::{
    Router,
    middleware::{from_fn, from_fn_with_state},
    routing::{delete, get, post},
};

use crate::services::{auth::AuthService, files::FileService};

mod assets;
mod error;
mod handlers;
mod security;

#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthService>,
    pub files: Arc<FileService>,
}

pub fn router(state: AppState) -> Router {
    // Every new route belongs here unless an ADR justifies otherwise.
    let protected = Router::new()
        .route("/session", get(handlers::session::current))
        .route("/events", get(handlers::events::stream))
        .route("/files", post(handlers::files::upload))
        .route("/files/{id}", delete(handlers::files::remove))
        .route(
            "/files/{id}/content",
            get(handlers::files::download).head(handlers::method_not_allowed),
        )
        .route_layer(from_fn_with_state(state.clone(), security::require_session));

    let api = Router::new()
        .route("/session", post(handlers::session::login))
        .merge(protected)
        .fallback(handlers::not_found);

    Router::new()
        .nest("/api", api)
        .fallback(assets::serve)
        .layer(from_fn(security::guard_request))
        .layer(from_fn(security::add_response_headers))
        .with_state(state)
}

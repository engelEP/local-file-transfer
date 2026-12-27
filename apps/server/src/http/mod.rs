//! HTTP adapter: turns requests into service calls and results into responses.

use std::sync::Arc;

use axum::{
    Router,
    middleware::{from_fn, from_fn_with_state},
    routing::{delete, get, post},
};

use crate::{
    domain::event::ServerEvent,
    services::{
        auth::AuthService,
        events::EventBus,
        files::{FilePolicy, FileService},
        presence::PresenceService,
        storage::Storage,
    },
};

mod assets;
mod error;
mod handlers;
mod security;

#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthService>,
    pub files: Arc<FileService>,
    pub presence: PresenceService,
    pub events: EventBus,
}

impl AppState {
    /// Builds the services, all of them publishing to the same event bus.
    pub fn new(pin: String, storage: Storage, policy: FilePolicy) -> Self {
        let events = EventBus::default();
        Self {
            auth: Arc::new(AuthService::new(pin)),
            files: Arc::new(FileService::new(storage, policy, events.clone())),
            presence: PresenceService::new(events.clone()),
            events,
        }
    }

    fn snapshot(&self) -> ServerEvent {
        ServerEvent::Snapshot {
            files: self.files.files(),
            transfers: self.files.transfers(),
            devices: self.presence.list(),
        }
    }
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

use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::{Stream, StreamExt, stream};
use tokio_stream::wrappers::{BroadcastStream, errors::BroadcastStreamRecvError};

use crate::http::AppState;

pub async fn stream(State(state): State<AppState>) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    // Subscribing before the snapshot avoids losing changes between the two.
    let updates = BroadcastStream::new(state.files.subscribe());
    let snapshot = state.files.snapshot();

    let events = stream::once(async move { snapshot })
        .chain(updates.map(move |update| match update {
            Ok(event) => event,
            Err(BroadcastStreamRecvError::Lagged(_)) => state.files.snapshot(),
        }))
        .map(|event| Event::default().json_data(event));

    Sse::new(events).keep_alive(KeepAlive::default())
}

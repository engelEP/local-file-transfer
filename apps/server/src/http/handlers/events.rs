use axum::{
    Extension,
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::{Stream, StreamExt, stream};
use tokio_stream::wrappers::{BroadcastStream, errors::BroadcastStreamRecvError};

use crate::{domain::device::Device, http::AppState};

pub async fn stream(
    State(state): State<AppState>,
    Extension(device): Extension<Device>,
) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    // Subscribing before the snapshot avoids losing changes between the two.
    let updates = BroadcastStream::new(state.events.subscribe());
    let connection = state.presence.connect(device);
    let snapshot = state.snapshot();

    let events = stream::once(async move { snapshot })
        .chain(updates.map(move |update| {
            // Owned by the stream: closing it disconnects the device.
            let _ = &connection;
            match update {
                Ok(event) => event,
                Err(BroadcastStreamRecvError::Lagged(_)) => state.snapshot(),
            }
        }))
        .map(|event| Event::default().json_data(event));

    Sse::new(events).keep_alive(KeepAlive::default())
}

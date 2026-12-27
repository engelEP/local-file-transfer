use tokio::sync::broadcast;

use crate::domain::event::ServerEvent;

const CHANNEL_CAPACITY: usize = 256;

/// Broadcasts events to every connected client.
#[derive(Debug, Clone)]
pub struct EventBus(broadcast::Sender<ServerEvent>);

impl Default for EventBus {
    fn default() -> Self {
        Self(broadcast::Sender::new(CHANNEL_CAPACITY))
    }
}

impl EventBus {
    pub fn publish(&self, event: ServerEvent) {
        // Only fails when nobody is listening, which is a normal situation.
        let _ = self.0.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ServerEvent> {
        self.0.subscribe()
    }
}

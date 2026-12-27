use std::sync::{Arc, Mutex};

use uuid::Uuid;

use super::{events::EventBus, lock};
use crate::domain::{device::Device, event::ServerEvent};

struct Entry {
    device: Device,
    /// The same device may have several tabs open.
    connections: usize,
}

/// Knows which devices have the application open right now.
#[derive(Clone)]
pub struct PresenceService {
    entries: Arc<Mutex<Vec<Entry>>>,
    events: EventBus,
}

impl PresenceService {
    pub fn new(events: EventBus) -> Self {
        Self {
            entries: Arc::default(),
            events,
        }
    }

    /// Connected devices, in order of arrival.
    pub fn list(&self) -> Vec<Device> {
        devices(&lock(&self.entries))
    }

    /// The device counts as connected for as long as the returned guard lives.
    pub fn connect(&self, device: Device) -> ConnectionGuard {
        let device_id = device.id;
        let mut entries = lock(&self.entries);
        if let Some(entry) = entries.iter_mut().find(|entry| entry.device.id == device_id) {
            entry.connections += 1;
        } else {
            tracing::info!(device = ?device.name, "Device connected");
            entries.push(Entry {
                device,
                connections: 1,
            });
            self.publish(&entries);
        }
        ConnectionGuard {
            presence: self.clone(),
            device_id,
        }
    }

    fn disconnect(&self, device_id: Uuid) {
        let mut entries = lock(&self.entries);
        let Some(index) = entries.iter().position(|entry| entry.device.id == device_id) else {
            return;
        };
        entries[index].connections -= 1;
        if entries[index].connections == 0 {
            let entry = entries.remove(index);
            tracing::info!(device = ?entry.device.name, "Device disconnected");
            self.publish(&entries);
        }
    }

    /// Called while holding the lock so that events go out in order.
    fn publish(&self, entries: &[Entry]) {
        self.events.publish(ServerEvent::DevicesChanged {
            devices: devices(entries),
        });
    }
}

fn devices(entries: &[Entry]) -> Vec<Device> {
    entries.iter().map(|entry| entry.device.clone()).collect()
}

/// Dropping it ends the connection, however the client left.
pub struct ConnectionGuard {
    presence: PresenceService,
    device_id: Uuid,
}

impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        self.presence.disconnect(self.device_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_stays_connected_until_its_last_tab_closes() {
        let presence = PresenceService::new(EventBus::default());
        let (phone, computer) = (Device::new("Phone"), Device::new("Computer"));

        let first_tab = presence.connect(phone.clone());
        let second_tab = presence.connect(phone.clone());
        let _computer = presence.connect(computer.clone());
        assert_eq!(presence.list(), [phone.clone(), computer.clone()]);

        drop(first_tab);
        assert_eq!(presence.list(), [phone, computer.clone()]);
        drop(second_tab);
        assert_eq!(presence.list(), [computer]);
    }
}

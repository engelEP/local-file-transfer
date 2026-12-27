use serde::Serialize;
use uuid::Uuid;

const MAX_NAME_CHARS: usize = 40;
const FALLBACK_NAME: &str = "Device";

/// An authorized device; it exists for as long as its session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Device {
    pub id: Uuid,
    pub name: String,
}

impl Device {
    pub fn new(requested_name: &str) -> Self {
        let name: String = requested_name
            .trim()
            .chars()
            .filter(|character| !character.is_control())
            .take(MAX_NAME_CHARS)
            .collect();
        Self {
            id: Uuid::new_v4(),
            name: if name.is_empty() {
                FALLBACK_NAME.to_owned()
            } else {
                name
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_names() {
        assert_eq!(Device::new("  Pixel\n 9 ").name, "Pixel 9");
        assert_eq!(Device::new(" \t").name, FALLBACK_NAME);
        assert_eq!(Device::new(&"x".repeat(500)).name.len(), MAX_NAME_CHARS);
    }
}

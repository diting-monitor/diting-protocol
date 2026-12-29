//! Wire protocol definitions shared between `diting-agent` and `diting` Server.

pub mod event;
pub mod meta;
pub mod metric;

pub use event::AgentEvent;
pub use meta::NodeMeta;
pub use metric::NodeMetric;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Serialize a protocol message into compact JSON wire representation.
pub fn to_wire_json<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(value)
}

/// Deserialize a protocol message from JSON wire representation.
pub fn from_wire_json<T: DeserializeOwned>(raw: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct SmokeFrame {
        ok: bool,
    }

    #[test]
    fn wire_json_roundtrip_smoke() {
        let frame = SmokeFrame { ok: true };
        let encoded = to_wire_json(&frame).expect("serialize smoke frame");
        assert_eq!(encoded, r#"{"ok":true}"#);
        let decoded: SmokeFrame = from_wire_json(&encoded).expect("deserialize smoke frame");
        assert_eq!(decoded, frame);
    }
}

//! Internal events emitted by `diting-agent`, decoupled from transport.

use crate::{NodeMeta, NodeMetric};
use serde::{Deserialize, Serialize};

/// Immutable events produced by the Agent collector core.
///
/// Serialized directly with an internal `"type"` tag (`"meta"` or `"metric"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    Meta(NodeMeta),
    Metric(NodeMetric),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{from_wire_json, to_wire_json};

    const META_VECTOR: &str = include_str!("../spec/meta_frame.json");
    const METRIC_VECTOR: &str = include_str!("../spec/metric_frame.json");
    const METRIC_PARTIAL_VECTOR: &str = include_str!("../spec/metric_partial.json");

    #[test]
    fn metric_event_uses_snake_case_type_tag() {
        let event = AgentEvent::Metric(NodeMetric {
            cpu: Some(12.5),
            mem_used: Some(100),
            ..Default::default()
        });

        let json = to_wire_json(&event).expect("serialize AgentEvent::Metric");
        assert_eq!(json, r#"{"type":"metric","cpu":12.5,"mem_used":100}"#);

        let decoded: AgentEvent = from_wire_json(&json).expect("deserialize AgentEvent::Metric");
        assert_eq!(decoded, event);
    }

    #[test]
    fn meta_spec_vector_roundtrips() {
        let event: AgentEvent = from_wire_json(META_VECTOR).expect("parse meta spec vector");
        assert!(matches!(event, AgentEvent::Meta(_)));

        let reencoded = to_wire_json(&event).expect("reencode meta event");
        assert!(reencoded.starts_with(r#"{"type":"meta","#));

        let reparsed: AgentEvent = from_wire_json(&reencoded).expect("reparse meta event");
        assert_eq!(reparsed, event);
    }

    #[test]
    fn full_metric_spec_vector_roundtrips_under_320_bytes() {
        let event: AgentEvent = from_wire_json(METRIC_VECTOR).expect("parse metric spec vector");

        let compact = to_wire_json(&event).expect("serialize compact metric event");
        assert!(
            compact.len() <= 320,
            "expected compact AgentEvent::Metric <= 320 bytes, got {} bytes: {compact}",
            compact.len()
        );

        let reparsed: AgentEvent = from_wire_json(&compact).expect("reparse compact metric event");
        assert_eq!(reparsed, event);
    }

    #[test]
    fn partial_metric_spec_vector_omits_missing_fields() {
        let event: AgentEvent =
            from_wire_json(METRIC_PARTIAL_VECTOR).expect("parse partial metric spec vector");
        let compact = to_wire_json(&event).expect("serialize partial metric event");

        assert_eq!(compact, r#"{"type":"metric","cpu":3.25}"#);
        assert!(!compact.contains("mem_used"));
        assert!(!compact.contains("disk_used"));
    }
}

//! Static host metadata reported on connection handshake and on change.

use serde::{Deserialize, Serialize};

/// Static hardware, OS, and identity metadata for a monitored node.
///
/// Sent once after WebSocket connection establishment, and re-sent when
/// public IP addresses or monitored network interfaces change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeMeta {
    pub version: String,
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub arch: String,
    pub virt: String,
    pub boot_id: String,
    pub boot_time: u64,
    pub iface_hash: String,
    pub cpu_model: String,
    pub cpu_cores: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv4: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<String>,
    pub interfaces: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{from_wire_json, to_wire_json};

    fn sample_meta() -> NodeMeta {
        NodeMeta {
            version: "0.1.0".to_string(),
            hostname: "tokyo-edge-01".to_string(),
            os: "Debian 12".to_string(),
            kernel: "6.1.0-21-amd64".to_string(),
            arch: "x86_64".to_string(),
            virt: "kvm".to_string(),
            boot_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            boot_time: 1_765_800_000,
            iface_hash: "a1b2c3d4".to_string(),
            cpu_model: "AMD EPYC 7763".to_string(),
            cpu_cores: 2,
            mem_total: Some(2_147_483_648),
            disk_total: None,
            ipv4: Some("203.0.113.10".to_string()),
            ipv6: None,
            interfaces: vec!["eth0".to_string(), "wg0".to_string()],
        }
    }

    #[test]
    fn node_meta_roundtrip_and_omits_none_ip() {
        let meta = sample_meta();
        let json = to_wire_json(&meta).expect("serialize NodeMeta");

        assert!(json.contains(r#""ipv4":"203.0.113.10""#));
        assert!(!json.contains("ipv6"));
        assert!(!json.contains("disk_total"));

        let decoded: NodeMeta = from_wire_json(&json).expect("deserialize NodeMeta");
        assert_eq!(decoded, meta);
    }
}

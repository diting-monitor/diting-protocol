//! High-frequency dynamic metrics emitted every second by `diting-agent`.

use serde::{Deserialize, Serialize};

/// Self-contained 1-second dynamic snapshot (carries both `used` and `total`).
///
/// Every numeric field is `Option<T>` and omitted from JSON when `None`, so
/// failed readings or first-tick baselines are never confused with `0`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NodeMetric {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_cores: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub procs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_in: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_out: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_in_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_out_total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{from_wire_json, to_wire_json};

    #[test]
    fn full_core_metric_stays_compact_under_320_bytes() {
        let metric = NodeMetric {
            cpu: Some(14.52),
            cpu_cores: Some(2),
            load: Some([0.18, 0.22, 0.19]),
            procs: Some(128),
            mem_used: Some(642_252_800),
            mem_total: Some(2_147_483_648),
            swap_used: Some(0),
            swap_total: Some(1_073_741_824),
            disk_used: Some(8_589_934_592),
            disk_total: Some(42_949_672_960),
            net_in: Some(124_800),
            net_out: Some(512_400),
            net_in_total: Some(9_823_411_200),
            net_out_total: Some(18_423_901_200),
            tcp: Some(42),
            udp: Some(5),
        };

        let json = to_wire_json(&metric).expect("serialize full NodeMetric");
        assert!(
            json.len() <= 320,
            "expected compact metric <= 320 bytes, got {} bytes: {json}",
            json.len()
        );

        let decoded: NodeMetric = from_wire_json(&json).expect("deserialize NodeMetric");
        assert_eq!(decoded, metric);
    }

    #[test]
    fn missing_fields_are_omitted_not_zero() {
        let metric = NodeMetric {
            cpu: Some(1.5),
            ..Default::default()
        };

        let json = to_wire_json(&metric).expect("serialize partial NodeMetric");
        assert_eq!(json, r#"{"cpu":1.5}"#);

        let decoded: NodeMetric = from_wire_json(&json).expect("deserialize partial NodeMetric");
        assert_eq!(decoded, metric);
        assert_eq!(decoded.mem_used, None);
    }
}

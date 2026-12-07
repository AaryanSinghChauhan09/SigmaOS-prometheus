//! SigmaOS Prometheus metrics manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum PrometheusError {
    InvalidMetric(String),
}
impl fmt::Display for PrometheusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMetric(e) => write!(f, "invalid metric: {e}"),
        }
    }
}
impl std::error::Error for PrometheusError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub labels: BTreeMap<String, String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PrometheusConfig {
    pub metrics: BTreeMap<String, Metric>,
}

impl PrometheusConfig {
    pub fn new() -> Self {
        Self {
            metrics: BTreeMap::new(),
        }
    }
    pub fn add_metric(&mut self, metric: Metric) -> Result<(), PrometheusError> {
        if metric.name.is_empty() {
            return Err(PrometheusError::InvalidMetric("name empty".into()));
        }
        self.metrics.insert(metric.name.clone(), metric);
        Ok(())
    }
    pub fn list_metrics(&self) -> Vec<&Metric> {
        self.metrics.values().collect()
    }
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for PrometheusConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_metric() {
        let mut cfg = PrometheusConfig::new();
        cfg.add_metric(Metric {
            name: "cpu_usage".to_string(),
            value: 50.0,
            labels: BTreeMap::new(),
        })
        .unwrap();
        assert_eq!(cfg.list_metrics().len(), 1);
    }
}

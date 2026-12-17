pub mod cpu_ram;
pub mod gpu;

use std::collections::BTreeMap;

use crate::core::models::{TelemetrySnapshot, TelemetryThresholds};

use self::cpu_ram::CpuRamCollector;
use self::gpu::GpuCollector;

/// Modular boundary implemented by every hardware telemetry collector.
pub trait TelemetryProvider: Send {
    fn name(&self) -> &'static str;
    fn collect(&mut self, out: &mut BTreeMap<String, f64>);
}

/// Aggregates all active `TelemetryProvider` instances and evaluates threshold levels.
pub struct TelemetryHub {
    providers: Vec<Box<dyn TelemetryProvider>>,
}

impl TelemetryHub {
    pub fn with_builtins() -> Self {
        Self {
            providers: vec![
                Box::new(CpuRamCollector::new()),
                Box::new(GpuCollector::new()),
            ],
        }
    }

    pub fn from_providers(providers: Vec<Box<dyn TelemetryProvider>>) -> Self {
        Self { providers }
    }

    pub fn collect_snapshot(&mut self, thresholds: &TelemetryThresholds) -> TelemetrySnapshot {
        let mut metrics = BTreeMap::new();
        for provider in &mut self.providers {
            provider.collect(&mut metrics);
        }
        let levels = thresholds.evaluate_metrics(&metrics);
        TelemetrySnapshot { metrics, levels }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::{MetricThreshold, TelemetrySeverity};

    struct StaticProvider(Vec<(&'static str, f64)>);

    impl TelemetryProvider for StaticProvider {
        fn name(&self) -> &'static str {
            "static"
        }

        fn collect(&mut self, out: &mut BTreeMap<String, f64>) {
            for (k, v) in &self.0 {
                out.insert((*k).to_string(), *v);
            }
        }
    }

    #[test]
    fn evaluates_default_and_custom_telemetry_thresholds() {
        let defaults = TelemetryThresholds::default();
        assert!(defaults.is_valid());

        let mut hub = TelemetryHub::from_providers(vec![Box::new(StaticProvider(vec![
            ("cpu_percent", 42.0),
            ("ram_percent", 80.0),
            ("gpu_temp_c", 64.9),
        ]))]);
        let snap1 = hub.collect_snapshot(&defaults);
        assert_eq!(snap1.levels["cpu_percent"], TelemetrySeverity::Normal);
        assert_eq!(snap1.levels["ram_percent"], TelemetrySeverity::Warn);
        assert_eq!(snap1.levels["gpu_temp_c"], TelemetrySeverity::Normal);

        let mut hub_warn = TelemetryHub::from_providers(vec![Box::new(StaticProvider(vec![
            ("gpu_temp_c", 65.0),
        ]))]);
        assert_eq!(
            hub_warn.collect_snapshot(&defaults).levels["gpu_temp_c"],
            TelemetrySeverity::Warn
        );

        let mut hub_danger = TelemetryHub::from_providers(vec![Box::new(StaticProvider(vec![
            ("gpu_temp_c", 80.0),
        ]))]);
        assert_eq!(
            hub_danger.collect_snapshot(&defaults).levels["gpu_temp_c"],
            TelemetrySeverity::Danger
        );

        let custom = TelemetryThresholds {
            gpu_temp_c: MetricThreshold {
                warn: 72.0,
                danger: 88.0,
            },
            ..defaults
        };
        assert_eq!(
            hub_danger.collect_snapshot(&custom).levels["gpu_temp_c"],
            TelemetrySeverity::Warn
        );
    }

    #[test]
    fn rejects_invalid_threshold_ordering() {
        let invalid = TelemetryThresholds {
            gpu_temp_c: MetricThreshold {
                warn: 85.0,
                danger: 70.0,
            },
            ..TelemetryThresholds::default()
        };
        assert!(!invalid.is_valid());
    }
}

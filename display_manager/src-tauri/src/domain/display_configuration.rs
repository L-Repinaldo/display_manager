
use crate::domain::monitor_configuration::MonitorConfiguration;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayConfiguration {
    monitors: Vec<MonitorConfiguration>,
    primary_monitor_id: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DisplayConfigurationError {
    EmptyConfiguration,
    DuplicateMonitorID,
    NoEnabledMonitor,
    InvalidPrimaryMonitor,
}

impl DisplayConfiguration {
    pub fn new(
        monitors: Vec<MonitorConfiguration>,
        primary_monitor_id: String,
    ) -> Result<Self, DisplayConfigurationError> {
        if monitors.is_empty() {
            return Err(DisplayConfigurationError::EmptyConfiguration);
        }

        let mut monitor_ids = HashSet::new();

        for monitor in &monitors {
            if !monitor_ids.insert(monitor.monitor_id()) {
                return Err(DisplayConfigurationError::DuplicateMonitorID);
            }
        }

        let enabled_monitors: Vec<_> = monitors
            .iter()
            .filter(|monitor| monitor.enabled())
            .collect();

        if enabled_monitors.is_empty() {
            return Err(DisplayConfigurationError::NoEnabledMonitor);
        }

        let primary_is_valid = enabled_monitors
            .iter()
            .any(|monitor| monitor.monitor_id() == primary_monitor_id);

        if !primary_is_valid {
            return Err(DisplayConfigurationError::InvalidPrimaryMonitor);
        }

        Ok(Self {
            monitors,
            primary_monitor_id,
        })
    }

    pub fn monitors(&self) -> &[MonitorConfiguration] {
        &self.monitors
    }

    pub fn primary_monitor_id(&self) -> &str {
        &self.primary_monitor_id
    }
}

#[cfg(test)]
#[path = "display_configuration/tests.rs"]
mod tests;
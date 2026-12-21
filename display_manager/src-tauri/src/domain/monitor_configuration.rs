use crate::domain::display_mode::DisplayMode;
use crate::domain::display_position::DisplayPosition;

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorConfiguration {
    monitor_id: String,
    enabled: bool,
    mode: Option<DisplayMode>,
    scale: Option<f64>,
    position: Option<DisplayPosition>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MonitorConfigurationError {
    InvalidMonitorID,
    EnabledWithoutMode,
    DisabledWithMode,
    InvalidScale,
}

impl MonitorConfiguration {
    pub fn new(
        monitor_id: String,
        enabled: bool,
        mode: Option<DisplayMode>,
        scale: Option<f64>,
        position: Option<DisplayPosition>,
    ) -> Result<Self, MonitorConfigurationError> {
        if monitor_id.trim().is_empty() {
            return Err(MonitorConfigurationError::InvalidMonitorID);
        }

        if enabled && mode.is_none() {
            return Err(MonitorConfigurationError::EnabledWithoutMode);
        }

        if !enabled && mode.is_some() {
            return Err(MonitorConfigurationError::DisabledWithMode);
        }

        if let Some(scale) = scale {
            if scale <= 0.0 || !scale.is_finite() {
                return Err(MonitorConfigurationError::InvalidScale);
            }
        }

        Ok(Self {
            monitor_id,
            enabled,
            mode,
            scale,
            position,
        })
    }

    pub fn monitor_id(&self) -> &str {
        &self.monitor_id
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn mode(&self) -> Option<DisplayMode> {
        self.mode
    }

    pub fn scale(&self) -> Option<f64> {
        self.scale
    }

    pub fn position(&self) -> Option<DisplayPosition> {
        self.position
    }
}

#[cfg(test)]
#[path = "monitor_configuration/tests.rs"]
mod tests;

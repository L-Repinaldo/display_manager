use crate::domain::display_mode::DisplayMode;
use crate::domain::display_position::DisplayPosition;

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorConfiguration {
    monitor_id: String,
    enabled: bool,
    mode: Option<DisplayMode>,
    scale: Option<f64>,
    position: Option<DisplayPosition>,
    transform: u8,
    mirror_of: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MonitorConfigurationError {
    InvalidMonitorID,
    EnabledWithoutMode,
    DisabledWithMode,
    InvalidScale,
    InvalidTransform,
    InvalidMirrorTarget,
}

impl MonitorConfiguration {
    pub fn new(
        monitor_id: String,
        enabled: bool,
        mode: Option<DisplayMode>,
        scale: Option<f64>,
        position: Option<DisplayPosition>,
    ) -> Result<Self, MonitorConfigurationError> {
        Self::with_layout(monitor_id, enabled, mode, scale, position, 0, None)
    }

    pub fn with_layout(
        monitor_id: String,
        enabled: bool,
        mode: Option<DisplayMode>,
        scale: Option<f64>,
        position: Option<DisplayPosition>,
        transform: u8,
        mirror_of: Option<String>,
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

        if let Some(scale) = scale
            && (scale <= 0.0 || !scale.is_finite()) {
                return Err(MonitorConfigurationError::InvalidScale);
        }

        if transform > 7 {
            return Err(MonitorConfigurationError::InvalidTransform);
        }
        if mirror_of.as_deref() == Some(monitor_id.as_str()) {
            return Err(MonitorConfigurationError::InvalidMirrorTarget);
        }
        if mirror_of.is_some() && !enabled {
            return Err(MonitorConfigurationError::InvalidMirrorTarget);
        }
        if mirror_of.as_ref().is_some_and(|target| target.trim().is_empty()) {
            return Err(MonitorConfigurationError::InvalidMirrorTarget);
        }

        Ok(Self {
            monitor_id,
            enabled,
            mode,
            scale,
            position,
            transform,
            mirror_of,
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

    pub fn transform(&self) -> u8 { self.transform }

    pub fn mirror_of(&self) -> Option<&str> { self.mirror_of.as_deref() }
}

#[cfg(test)]
#[path = "monitor_configuration/tests.rs"]
mod tests;

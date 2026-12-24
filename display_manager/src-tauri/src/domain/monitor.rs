use crate::domain::resolution::Resolution;

#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    id: String,
    name: Option<String>,
    connected: bool,
    enabled: bool,
    resolution: Option<Resolution>,
    available_resolutions: Vec<Resolution>,
    refresh_rate: Option<f64>,
    scale: Option<f64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MonitorError {
    InvalidID,
    DisconnectedButEnabled,
    InvalidRefreshRate,
    InvalidScale,
    DisconnectedWithResolution,
    DisabledWithResolution,
    EnabledWithoutResolution,
    ResolutionNotAvailable,
}

impl Monitor {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        name: Option<String>,
        connected: bool,
        enabled: bool,
        resolution: Option<Resolution>,
        available_resolutions: Vec<Resolution>,
        refresh_rate: Option<f64>,
        scale: Option<f64>,
    ) -> Result<Self, MonitorError> {
        if id.trim().is_empty() {
            return Err(MonitorError::InvalidID);
        }

        if !connected && enabled {
            return Err(MonitorError::DisconnectedButEnabled);
        }

        if !connected && resolution.is_some() {
            return Err(MonitorError::DisconnectedWithResolution);
        }

        if !enabled && resolution.is_some() {
            return Err(MonitorError::DisabledWithResolution);
        }

        if enabled && resolution.is_none() {
            return Err(MonitorError::EnabledWithoutResolution);
        }

        if !available_resolutions.is_empty()
            && resolution.is_some()
            && !available_resolutions.contains(&resolution.unwrap())
        {
            return Err(MonitorError::ResolutionNotAvailable);
        }

        if let Some(rate) = refresh_rate
            && !(rate > 0.0 && rate.is_finite()) {
                return Err(MonitorError::InvalidRefreshRate);
        }

        if let Some(scale) = scale
            && !(scale > 0.0 && scale.is_finite()) {
                return Err(MonitorError::InvalidScale);
        }

        Ok(Self {
            id,
            name,
            connected,
            enabled,
            resolution,
            available_resolutions,
            refresh_rate,
            scale,
        })
    }
}

#[cfg(test)]
#[path = "monitor/tests.rs"]
mod tests;

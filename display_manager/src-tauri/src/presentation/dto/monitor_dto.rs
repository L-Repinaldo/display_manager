use serde::Serialize;

use crate::domain::monitor::Monitor;
use crate::domain::resolution::Resolution;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolutionDto {
    width: u32,
    height: u32,
}

impl From<&Resolution> for ResolutionDto {
    fn from(resolution: &Resolution) -> Self {
        Self {
            width: resolution.width(),
            height: resolution.height(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDto {
    id: String,
    name: Option<String>,
    connected: bool,
    enabled: bool,
    resolution: Option<ResolutionDto>,
    available_resolutions: Vec<ResolutionDto>,
    refresh_rate: Option<f64>,
    scale: Option<f64>,
}

impl From<&Monitor> for MonitorDto {
    fn from(monitor: &Monitor) -> Self {
        Self {
            id: monitor.id().to_owned(),
            name: monitor.name().map(str::to_owned),
            connected: monitor.connected(),
            enabled: monitor.enabled(),
            resolution: monitor.resolution().map(ResolutionDto::from),
            available_resolutions: monitor
                .available_resolutions()
                .iter()
                .map(ResolutionDto::from)
                .collect(),
            refresh_rate: monitor.refresh_rate(),
            scale: monitor.scale(),
        }
    }
}

#[cfg(test)]
#[path = "monitor_dto/tests.rs"]
mod tests;

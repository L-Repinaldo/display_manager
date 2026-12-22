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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorConfigurationDto {
    pub monitor_id: String,
    pub enabled: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub refresh_rate: Option<f64>,
    pub scale: Option<f64>,
    pub x: Option<i32>,
    pub y: Option<i32>,
    #[serde(default)]
    pub transform: u8,
    pub mirror_of: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayConfigurationDto {
    pub monitors: Vec<MonitorConfigurationDto>,
    pub primary_monitor_id: String,
}

impl From<&crate::domain::display_configuration::DisplayConfiguration> for DisplayConfigurationDto {
    fn from(configuration: &crate::domain::display_configuration::DisplayConfiguration) -> Self {
        let monitors = configuration.monitors().iter().map(|monitor| {
            let mode = monitor.mode();
            let position = monitor.position();
            MonitorConfigurationDto {
                monitor_id: monitor.monitor_id().to_owned(), enabled: monitor.enabled(),
                width: mode.map(|m| m.resolution().width()), height: mode.map(|m| m.resolution().height()),
                refresh_rate: mode.map(|m| m.refresh_rate()), scale: monitor.scale(),
                x: position.map(|p| p.x()), y: position.map(|p| p.y()), transform: monitor.transform(),
                mirror_of: monitor.mirror_of().map(str::to_owned),
            }
        }).collect();
        Self { monitors, primary_monitor_id: configuration.primary_monitor_id().to_owned() }
    }
}

impl TryFrom<DisplayConfigurationDto> for crate::domain::display_configuration::DisplayConfiguration {
    type Error = String;
    fn try_from(dto: DisplayConfigurationDto) -> Result<Self, Self::Error> {
        use crate::domain::{display_mode::DisplayMode, display_position::DisplayPosition, monitor_configuration::MonitorConfiguration, resolution::Resolution};
        let mut monitors = Vec::new();
        for item in dto.monitors {
            let mode = match (item.width, item.height, item.refresh_rate) {
                (Some(w), Some(h), Some(rate)) => Some(DisplayMode::new(Resolution::new(w,h).map_err(|e| format!("Invalid resolution: {e:?}"))?, rate).map_err(|e| format!("Invalid refresh rate: {e:?}"))?),
                (None, None, None) if !item.enabled => None,
                _ => return Err(format!("Incomplete mode for {}", item.monitor_id)),
            };
            let position = match (item.x, item.y) { (Some(x),Some(y)) => Some(DisplayPosition::new(x,y)), (None,None) => None, _ => return Err("Position requires both x and y".into()) };
            monitors.push(MonitorConfiguration::with_layout(item.monitor_id,item.enabled,mode,item.scale,position,item.transform,item.mirror_of).map_err(|e| format!("Invalid monitor configuration: {e:?}"))?);
        }
        crate::domain::display_configuration::DisplayConfiguration::new(monitors,dto.primary_monitor_id).map_err(|e| format!("Invalid display configuration: {e:?}"))
    }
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

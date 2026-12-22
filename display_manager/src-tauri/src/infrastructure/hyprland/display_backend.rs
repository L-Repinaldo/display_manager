use std::process::Command;

use crate::application::ports::display_backend::{DisplayBackend, DisplayBackendError};
use crate::domain::display_configuration::DisplayConfiguration;
use crate::domain::monitor::Monitor;
use crate::domain::resolution::Resolution;
use crate::domain::display_mode::DisplayMode;
use crate::domain::display_position::DisplayPosition;
use crate::domain::monitor_configuration::MonitorConfiguration;

use super::models::HyprlandMonitor;

pub struct HyprlandDisplayBackend;

impl Default for HyprlandDisplayBackend {
    fn default() -> Self { Self::new() }
}

impl HyprlandDisplayBackend {
    pub fn new() -> Self {
        Self
    }

    fn execute(&self, args: &[&str]) -> Result<String, DisplayBackendError> {
        self.apply_monitor_rule(
            &format!("{},{}", config.monitor_id(), rule)
        )?;

        if !output.status.success() {
            return Err(DisplayBackendError::new(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }

        String::from_utf8(output.stdout)
            .map_err(|error| DisplayBackendError::new(format!("Invalid UTF-8 response: {error}")))
    }

    fn parse_monitors(&self, json: &str) -> Result<Vec<Monitor>, DisplayBackendError> {
        let monitors: Vec<HyprlandMonitor> = serde_json::from_str(json).map_err(|error| {
            DisplayBackendError::new(format!("Failed to parse Hyprland monitors: {error}"))
        })?;

        monitors.into_iter().map(Self::convert_monitor).collect()
    }

    fn convert_monitor(monitor: HyprlandMonitor) -> Result<Monitor, DisplayBackendError> {
        let enabled = !monitor.disabled;

        let resolution = if enabled {
            Some(
                Resolution::new(monitor.width, monitor.height).map_err(|error| {
                    DisplayBackendError::new(format!("Invalid monitor resolution: {error:?}"))
                })?,
            )
        } else {
            None
        };

        let mut available_resolutions = Vec::new();

        for mode in monitor.available_modes {
            if let Some(resolution) = Self::parse_mode_resolution(&mode)
                && !available_resolutions.contains(&resolution) {
                    available_resolutions.push(resolution);
            }
        }

        Monitor::new(
            monitor.name,
            monitor.description,
            true,
            enabled,
            resolution,
            available_resolutions,
            monitor.refresh_rate,
            monitor.scale,
        )
        .map_err(|error| DisplayBackendError::new(format!("Invalid monitor data: {error:?}")))
    }

    fn parse_mode_resolution(mode: &str) -> Option<Resolution> {
        let resolution_part = mode.split('@').next()?;

        let (width, height) = resolution_part.split_once('x')?;

        let width = width.parse::<u32>().ok()?;
        let height = height.parse::<u32>().ok()?;

        Resolution::new(width, height).ok()
    }
}

impl DisplayBackend for HyprlandDisplayBackend {
    fn list_monitors(&self) -> Result<Vec<Monitor>, DisplayBackendError> {
        let output = self.execute(&["-j", "monitors"])?;

        self.parse_monitors(&output)
    }

    fn get_configuration(&self) -> Result<DisplayConfiguration, DisplayBackendError> {
        let monitors = self.list_monitors()?;
        let mut configs = Vec::new();
        let mut primary = None;
        for m in monitors {
            let mode = match m.resolution() {
                Some(r) => Some(DisplayMode::new(*r, m.refresh_rate().unwrap_or(60.0))
                    .map_err(|e| DisplayBackendError::new(format!("Invalid mode: {e:?}")))?),
                None => None,
            };
            let config = MonitorConfiguration::new(m.id().to_owned(), m.enabled(), mode, m.scale(), Some(DisplayPosition::new(0, 0)))
                .map_err(|e| DisplayBackendError::new(format!("Invalid configuration: {e:?}")))?;
            if m.enabled() && primary.is_none() { primary = Some(m.id().to_owned()); }
            configs.push(config);
        }
        let primary = primary.ok_or_else(|| DisplayBackendError::new("Hyprland has no enabled monitors"))?;
        DisplayConfiguration::new(configs, primary).map_err(|e| DisplayBackendError::new(format!("Invalid configuration: {e:?}")))
    }

    fn apply_configuration(
        &self,
        configuration: &DisplayConfiguration,
    ) -> Result<(), DisplayBackendError> {
        let available = self.list_monitors()?;
        for config in configuration.monitors() {
            if !available.iter().any(|m| m.id() == config.monitor_id()) {
                return Err(DisplayBackendError::new(format!("Monitor {} is not connected", config.monitor_id())));
            }
            let rule = if !config.enabled() { "disable".to_string() } else {
                let mode = config.mode().ok_or_else(|| DisplayBackendError::new("Enabled monitor has no mode"))?;
                let r = mode.resolution();
                let position = config.position().unwrap_or(DisplayPosition::new(0, 0));
                let scale = config.scale().unwrap_or(1.0);
                let transform = if config.transform() == 0 { String::new() } else { format!(", transform,{}", config.transform()) };
                let mirror = config.mirror_of().map(|v| format!(" {v}")).unwrap_or_default();
                format!("{}x{}@{} {}x{} {}{}{}", r.width(), r.height(), mode.refresh_rate(), position.x(), position.y(), scale, transform, mirror)
            };
            let output = Command::new("hyprctl").args(["keyword", "monitor", &format!("{},{}", config.monitor_id(), rule)]).output()
                .map_err(|e| DisplayBackendError::new(format!("Failed to execute hyprctl: {e}")))?;
            if !output.status.success() { return Err(DisplayBackendError::new(String::from_utf8_lossy(&output.stderr).to_string())); }
        }
        Ok(())
    }

    fn apply_monitor_rule(&self, rule: &str) -> Result<(), DisplayBackendError> {
        self.execute(&["keyword", "monitor", rule])?;
        Ok(())
    }
}
#[cfg(test)]
#[path = "display_backend/tests.rs"]
mod tests;

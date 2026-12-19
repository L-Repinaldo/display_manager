
use std::process::Command;

use crate::application::ports::display_backend::{
    DisplayBackend,
    DisplayBackendError,
};
use crate::domain::display_configuration::DisplayConfiguration;
use crate::domain::monitor::Monitor;
use crate::domain::resolution::Resolution;

use super::models::HyprlandMonitor;

pub struct HyprlandDisplayBackend;

impl HyprlandDisplayBackend {
    pub fn new() -> Self {
        Self
    }

    fn execute(&self, args: &[&str]) -> Result<String, DisplayBackendError> {
        let output = Command::new("hyprctl")
            .args(args)
            .output()
            .map_err(|error| {
                DisplayBackendError::new(format!(
                    "Failed to execute hyprctl: {error}"
                ))
            })?;

        if !output.status.success() {
            return Err(DisplayBackendError::new(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }

        String::from_utf8(output.stdout).map_err(|error| {
            DisplayBackendError::new(format!(
                "Invalid UTF-8 response: {error}"
            ))
        })
    }

    fn parse_monitors(&self, json: &str) -> Result<Vec<Monitor>, DisplayBackendError> {
        let monitors: Vec<HyprlandMonitor> =
            serde_json::from_str(json).map_err(|error| {
                DisplayBackendError::new(format!(
                    "Failed to parse Hyprland monitors: {error}"
                ))
            })?;

        monitors
            .into_iter()
            .map(Self::convert_monitor)
            .collect()
    }

    fn convert_monitor(
        monitor: HyprlandMonitor,
    ) -> Result<Monitor, DisplayBackendError> {
        let enabled = !monitor.disabled;

        let resolution = if enabled {
            Some(
                Resolution::new(monitor.width, monitor.height)
                    .map_err(|error| {
                        DisplayBackendError::new(format!(
                            "Invalid monitor resolution: {error:?}"
                        ))
                    })?,
            )
        } else {
            None
        };

        let mut available_resolutions = Vec::new();

        for mode in monitor.available_modes {
            if let Some(resolution) = Self::parse_mode_resolution(&mode) {
                if !available_resolutions.contains(&resolution) {
                    available_resolutions.push(resolution);
                }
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
        .map_err(|error| {
            DisplayBackendError::new(format!(
                "Invalid monitor data: {error:?}"
            ))
        })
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

    fn get_configuration(
        &self,
    ) -> Result<DisplayConfiguration, DisplayBackendError> {
        Err(DisplayBackendError::new(
            "Get configuration is not implemented yet",
        ))
    }

    fn apply_configuration(
        &self,
        _configuration: &DisplayConfiguration,
    ) -> Result<(), DisplayBackendError> {
        Err(DisplayBackendError::new(
            "Apply configuration is not implemented yet",
        ))
    }
}
#[cfg(test)]
#[path = "display_backend/tests.rs"]
mod tests;
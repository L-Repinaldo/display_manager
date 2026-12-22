use std::process::Command;

use crate::application::ports::display_backend::{DisplayBackend, DisplayBackendError};
use crate::domain::{
    display_configuration::DisplayConfiguration,
    display_mode::DisplayMode,
    display_position::DisplayPosition,
    monitor::Monitor,
    monitor_configuration::MonitorConfiguration,
    resolution::Resolution,
};
use super::models::HyprlandMonitor;

pub struct HyprlandDisplayBackend;

impl Default for HyprlandDisplayBackend { fn default() -> Self { Self::new() } }

impl HyprlandDisplayBackend {
    pub fn new() -> Self { Self }

    fn execute(&self, args: &[&str]) -> Result<String, DisplayBackendError> {
        let output = Command::new("hyprctl").args(args).output()
            .map_err(|e| DisplayBackendError::new(format!("Failed to execute hyprctl: {e}")))?;
        if !output.status.success() {
            return Err(DisplayBackendError::new(String::from_utf8_lossy(&output.stderr).trim().to_owned()));
        }
        String::from_utf8(output.stdout).map_err(|e| DisplayBackendError::new(format!("Invalid hyprctl response: {e}")))
    }

    fn raw_monitors(&self) -> Result<Vec<HyprlandMonitor>, DisplayBackendError> {
        serde_json::from_str(&self.execute(&["-j", "monitors", "all"])?).map_err(|e| DisplayBackendError::new(format!("Invalid monitor response from Hyprland: {e}")))
    }

    fn parse_mode(mode: &str) -> Option<(Resolution, f64)> {
        let (dimensions, rate) = mode.split_once('@')?;
        let (w, h) = dimensions.split_once('x')?;
        Some((Resolution::new(w.parse().ok()?, h.parse().ok()?).ok()?, rate.trim_end_matches("Hz").parse().ok()?))
    }
    fn parse_mode_resolution(mode: &str) -> Option<Resolution> { Self::parse_mode(mode).map(|(resolution, _)| resolution) }
    fn parse_monitors(&self, json: &str) -> Result<Vec<Monitor>, DisplayBackendError> {
        let raw: Vec<HyprlandMonitor> = serde_json::from_str(json).map_err(|e| DisplayBackendError::new(format!("Invalid monitor response from Hyprland: {e}")))?;
        raw.into_iter().map(|m| {
            let enabled = !m.disabled;
            let resolution = if enabled { Some(Resolution::new(m.width, m.height).map_err(|e| DisplayBackendError::new(format!("Invalid monitor resolution: {e:?}")))?) } else { None };
            let available = m.available_modes.iter().filter_map(|v| Self::parse_mode_resolution(v)).fold(Vec::new(), |mut out, r| { if !out.contains(&r) { out.push(r); } out });
            Monitor::new(m.name, m.description, true, enabled, resolution, available, m.refresh_rate, m.scale).map_err(|e| DisplayBackendError::new(format!("Invalid monitor data: {e:?}")))
        }).collect()
    }

    fn rule(config: &MonitorConfiguration) -> Result<String, DisplayBackendError> {
        if !config.enabled() { return Ok(format!("{},disable", config.monitor_id())); }
        let mode = config.mode().ok_or_else(|| DisplayBackendError::new("Enabled monitor is missing its mode"))?;
        let position = config.position().unwrap_or(DisplayPosition::new(0, 0));
        let mut rule = format!("{},{:}x{}@{},{}x{},{}", config.monitor_id(), mode.resolution().width(), mode.resolution().height(), mode.refresh_rate(), position.x(), position.y(), config.scale().unwrap_or(1.0));
        if config.transform() != 0 { rule.push_str(&format!(",transform,{}", config.transform())); }
        if let Some(target) = config.mirror_of() { rule.push_str(&format!(",mirror,{target}")); }
        Ok(rule)
    }
}

impl DisplayBackend for HyprlandDisplayBackend {
    fn list_monitors(&self) -> Result<Vec<Monitor>, DisplayBackendError> {
        self.parse_monitors(&self.execute(&["-j", "monitors", "all"])? )
    }

    fn get_configuration(&self) -> Result<DisplayConfiguration, DisplayBackendError> {
        let raw = self.raw_monitors()?;
        let primary = raw.iter().find(|m| m.focused && !m.disabled).or_else(|| raw.iter().find(|m| !m.disabled)).ok_or_else(|| DisplayBackendError::new("Hyprland has no enabled monitors"))?.name.clone();
        let configs = raw.into_iter().map(|m| {
            let mode = if m.disabled { None } else { Some(DisplayMode::new(Resolution::new(m.width, m.height).map_err(|e| DisplayBackendError::new(format!("Invalid resolution: {e:?}")))?, m.refresh_rate.unwrap_or(60.0)).map_err(|e| DisplayBackendError::new(format!("Invalid mode: {e:?}")))?) };
            MonitorConfiguration::with_layout(m.name, !m.disabled, mode, m.scale, Some(DisplayPosition::new(m.x, m.y)), m.transform, m.mirror_of.filter(|v| v != "none")).map_err(|e| DisplayBackendError::new(format!("Invalid configuration: {e:?}")))
        }).collect::<Result<Vec<_>, _>>()?;
        DisplayConfiguration::new(configs, primary).map_err(|e| DisplayBackendError::new(format!("Invalid configuration: {e:?}")))
    }

    fn apply_configuration(&self, configuration: &DisplayConfiguration) -> Result<(), DisplayBackendError> {
        let raw = self.raw_monitors()?;
        for config in configuration.monitors() {
            let monitor = raw.iter().find(|m| m.name == config.monitor_id()).ok_or_else(|| DisplayBackendError::new(format!("Monitor {} is not connected", config.monitor_id())))?;
            if config.enabled() && !monitor.available_modes.is_empty() {
                let mode = config.mode().expect("domain validates enabled monitor mode");
                let supported = monitor.available_modes.iter().filter_map(|m| Self::parse_mode(m)).any(|(resolution, rate)| resolution == mode.resolution() && (rate - mode.refresh_rate()).abs() < 0.02);
                if !supported { return Err(DisplayBackendError::new(format!("Mode {}x{}@{} is not supported by {}", mode.resolution().width(), mode.resolution().height(), mode.refresh_rate(), config.monitor_id()))); }
            }
            if let Some(target) = config.mirror_of()
                && (target == config.monitor_id() || !configuration.monitors().iter().any(|m| m.monitor_id() == target && m.enabled())) {
                return Err(DisplayBackendError::new(format!("Invalid mirror target {target}")));
            }
        }
        // Hyprland accepts multiple keyword commands through --batch; one request avoids
        // leaving a half-applied layout when a later rule is invalid.
        let commands = configuration.monitors().iter().map(Self::rule).collect::<Result<Vec<_>, _>>()?.into_iter().map(|rule| format!("keyword monitor {rule}")).collect::<Vec<_>>().join("; ");
        let response = self.execute(&["--batch", &commands])?;
        if response.lines().any(|line| !line.trim().is_empty() && !line.trim().eq_ignore_ascii_case("ok")) {
            return Err(DisplayBackendError::new(format!("Hyprland rejected monitor configuration: {}", response.trim())));
        }
        let after = self.raw_monitors()?;
        for config in configuration.monitors() {
            let observed = after.iter().find(|m| m.name == config.monitor_id()).ok_or_else(|| DisplayBackendError::new(format!("Monitor {} disappeared while applying configuration", config.monitor_id())))?;
            if observed.disabled == config.enabled() { return Err(DisplayBackendError::new(format!("Hyprland did not confirm the requested enabled state for {}", config.monitor_id()))); }
            if config.enabled() {
                let mode = config.mode().expect("domain validates enabled monitor mode");
                if observed.width != mode.resolution().width() || observed.height != mode.resolution().height() || (observed.refresh_rate.unwrap_or_default() - mode.refresh_rate()).abs() >= 0.02 || (observed.scale.unwrap_or(1.0) - config.scale().unwrap_or(1.0)).abs() > 0.001 || observed.x != config.position().unwrap_or(DisplayPosition::new(0,0)).x() || observed.y != config.position().unwrap_or(DisplayPosition::new(0,0)).y() || observed.transform != config.transform() {
                    return Err(DisplayBackendError::new(format!("Hyprland did not confirm the requested mode, scale, position or transform for {}", config.monitor_id())));
                }
                if let Some(target) = config.mirror_of()
                    && observed.mirror_of.as_deref() != Some(target) { return Err(DisplayBackendError::new(format!("Hyprland did not confirm mirroring {} to {target}", config.monitor_id()))); }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "display_backend/tests.rs"]
mod tests;

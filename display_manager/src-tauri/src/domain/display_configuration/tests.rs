
use super::*;
use crate::domain::display_mode::DisplayMode;
use crate::domain::display_position::DisplayPosition;
use crate::domain::monitor_configuration::MonitorConfiguration;
use crate::domain::resolution::Resolution;

fn valid_monitor(id: &str, enabled: bool) -> MonitorConfiguration {
    let mode = if enabled {
        let resolution = Resolution::new(1920, 1080).unwrap();
        Some(DisplayMode::new(resolution, 60.0).unwrap())
    } else {
        None
    };

    MonitorConfiguration::new(
        id.to_string(),
        enabled,
        mode,
        Some(1.0),
        Some(DisplayPosition::new(0, 0)),
    )
    .unwrap()
}

fn valid_configuration() -> DisplayConfiguration {
    DisplayConfiguration::new(
        vec![
            valid_monitor("HDMI-A-1", true),
            valid_monitor("eDP-1", true),
        ],
        "HDMI-A-1".to_string(),
    )
    .unwrap()
}

#[test]
fn should_create_valid_display_configuration() {
    let configuration = valid_configuration();

    assert_eq!(configuration.monitors().len(), 2);
    assert_eq!(configuration.primary_monitor_id(), "HDMI-A-1");
}

#[test]
fn should_reject_empty_configuration() {
    let configuration =
        DisplayConfiguration::new(vec![], "HDMI-A-1".to_string());

    assert_eq!(
        configuration,
        Err(DisplayConfigurationError::EmptyConfiguration)
    );
}

#[test]
fn should_reject_duplicate_monitor_ids() {
    let configuration = DisplayConfiguration::new(
        vec![
            valid_monitor("HDMI-A-1", true),
            valid_monitor("HDMI-A-1", true),
        ],
        "HDMI-A-1".to_string(),
    );

    assert_eq!(
        configuration,
        Err(DisplayConfigurationError::DuplicateMonitorID)
    );
}

#[test]
fn should_reject_configuration_without_enabled_monitors() {
    let configuration = DisplayConfiguration::new(
        vec![
            valid_monitor("HDMI-A-1", false),
            valid_monitor("eDP-1", false),
        ],
        "HDMI-A-1".to_string(),
    );

    assert_eq!(
        configuration,
        Err(DisplayConfigurationError::NoEnabledMonitor)
    );
}

#[test]
fn should_reject_nonexistent_primary_monitor() {
    let configuration = DisplayConfiguration::new(
        vec![valid_monitor("HDMI-A-1", true)],
        "DP-1".to_string(),
    );

    assert_eq!(
        configuration,
        Err(DisplayConfigurationError::InvalidPrimaryMonitor)
    );
}

#[test]
fn should_reject_disabled_primary_monitor() {
    let configuration = DisplayConfiguration::new(
        vec![
            valid_monitor("HDMI-A-1", true),
            valid_monitor("eDP-1", false),
        ],
        "eDP-1".to_string(),
    );

    assert_eq!(
        configuration,
        Err(DisplayConfigurationError::InvalidPrimaryMonitor)
    );
}

#[test]
fn should_accept_disabled_secondary_monitor() {
    let configuration = DisplayConfiguration::new(
        vec![
            valid_monitor("HDMI-A-1", true),
            valid_monitor("eDP-1", false),
        ],
        "HDMI-A-1".to_string(),
    );

    assert!(configuration.is_ok());
}

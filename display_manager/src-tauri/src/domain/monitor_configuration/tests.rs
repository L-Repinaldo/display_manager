use super::*;
use crate::domain::display_mode::DisplayMode;
use crate::domain::display_position::DisplayPosition;
use crate::domain::resolution::Resolution;

fn valid_mode() -> DisplayMode {
    let resolution = Resolution::new(1920, 1080).unwrap();
    DisplayMode::new(resolution, 60.0).unwrap()
}

#[test]
fn should_create_valid_monitor_configuration() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        true,
        Some(valid_mode()),
        Some(1.0),
        Some(DisplayPosition::new(0, 0)),
    );

    assert!(configuration.is_ok());
}

#[test]
fn should_reject_empty_monitor_id() {
    let configuration = MonitorConfiguration::new(
        "".to_string(),
        true,
        Some(valid_mode()),
        Some(1.0),
        None,
    );

    assert_eq!(
        configuration,
        Err(MonitorConfigurationError::InvalidMonitorID)
    );
}

#[test]
fn should_reject_enabled_without_mode() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        true,
        None,
        Some(1.0),
        None,
    );

    assert_eq!(
        configuration,
        Err(MonitorConfigurationError::EnabledWithoutMode)
    );
}

#[test]
fn should_reject_disabled_with_mode() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        false,
        Some(valid_mode()),
        Some(1.0),
        None,
    );

    assert_eq!(
        configuration,
        Err(MonitorConfigurationError::DisabledWithMode)
    );
}

#[test]
fn should_accept_disabled_without_mode() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        false,
        None,
        Some(1.0),
        None,
    );

    assert!(configuration.is_ok());
}

#[test]
fn should_reject_zero_scale() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        true,
        Some(valid_mode()),
        Some(0.0),
        None,
    );

    assert_eq!(
        configuration,
        Err(MonitorConfigurationError::InvalidScale)
    );
}

#[test]
fn should_reject_negative_scale() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        true,
        Some(valid_mode()),
        Some(-1.0),
        None,
    );

    assert_eq!(
        configuration,
        Err(MonitorConfigurationError::InvalidScale)
    );
}

#[test]
fn should_reject_nan_scale() {
    let configuration = MonitorConfiguration::new(
        "HDMI-A-1".to_string(),
        true,
        Some(valid_mode()),
        Some(f64::NAN),
        None,
    );

    assert_eq!(
        configuration,
        Err(MonitorConfigurationError::InvalidScale)
    );
} 
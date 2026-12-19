use super::*;
use crate::domain::resolution::Resolution;

#[test]
fn should_create_valid_monitor() {
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        Some("Dell P2422H".to_string()),
        true,
        true,
        Some(Resolution::new(1920, 1080).unwrap()),
        vec![
            Resolution::new(1920, 1080).unwrap(),
            Resolution::new(1280, 720).unwrap(),
        ],
        Some(60.0),
        Some(1.0),
    );

    assert!(monitor.is_ok());
}

#[test]
fn should_reject_empty_id() {
    let monitor = Monitor::new(
        "".to_string(),
        None,
        true,
        true,
        None,
        vec![],
        None,
        None,
    );

    assert_eq!(monitor, Err(MonitorError::InvalidID));
}

#[test]
fn should_reject_disconnected_enabled_monitor() {
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        false,
        true,
        None,
        vec![],
        None,
        None,
    );

    assert_eq!(
        monitor,
        Err(MonitorError::DisconnectedButEnabled)
    );
}


#[test]
fn should_accept_missing_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        None,
        Some(1.0),
    );

    assert!(monitor.is_ok());
}

#[test]
fn should_accept_missing_scale() {
    let resolution = Resolution::new(1920, 1080).unwrap();
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        Some(60.0),
        None,
    );

    assert!(monitor.is_ok());
}

#[test]
fn should_reject_zero_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        Some(0.0),
        None,
    );

    assert_eq!(monitor, Err(MonitorError::InvalidRefreshRate));
}

#[test]
fn should_reject_negative_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        Some(-60.0),
        None,
    );

    assert_eq!(monitor, Err(MonitorError::InvalidRefreshRate));
}

#[test]
fn should_reject_nan_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        Some(f64::NAN),
        None,
    );

    assert_eq!(monitor, Err(MonitorError::InvalidRefreshRate));
}

#[test]
fn should_reject_infinite_scale() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        Some(60.0),
        Some(f64::INFINITY),
    );

    assert_eq!(monitor, Err(MonitorError::InvalidScale));
}

#[test]
fn should_reject_zero_scale() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        Some(60.0),
        Some(0.0),
    );

    assert_eq!(monitor, Err(MonitorError::InvalidScale));
}


#[test]
fn should_reject_disconnected_monitor_with_resolution() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        false,
        false,
        Some(resolution),
        vec![],
        None,
        None,
    );

    assert_eq!(
        monitor,
        Err(MonitorError::DisconnectedWithResolution)
    );
}

#[test]
fn should_reject_disabled_monitor_with_resolution() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        false,
        Some(resolution),
        vec![resolution],
        None,
        None,
    );

    assert_eq!(
        monitor,
        Err(MonitorError::DisabledWithResolution)
    );
}

#[test]
fn should_reject_enabled_monitor_without_resolution() {
    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        None,
        vec![],
        None,
        None,
    );

    assert_eq!(
        monitor,
        Err(MonitorError::EnabledWithoutResolution)
    );
}

#[test]
fn should_reject_unavailable_resolution() {
    let current_resolution = Resolution::new(1920, 1080).unwrap();
    let available_resolution = Resolution::new(1280, 720).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(current_resolution),
        vec![available_resolution],
        None,
        None,
    );

    assert_eq!(
        monitor,
        Err(MonitorError::ResolutionNotAvailable)
    );
}

#[test]
fn should_accept_monitor_without_available_resolutions() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(resolution),
        vec![],
        None,
        None,
    );

    assert!(monitor.is_ok());
}
use super::*;
use crate::domain::resolution::Resolution;

#[test]
fn should_create_valid_display_mode() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let mode = DisplayMode::new(resolution, 60.0);

    assert!(mode.is_ok());
}

#[test]
fn should_reject_zero_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let mode = DisplayMode::new(resolution, 0.0);

    assert_eq!(mode, Err(DisplayModeError::InvalidRefreshRate));
}

#[test]
fn should_reject_negative_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let mode = DisplayMode::new(resolution, -60.0);

    assert_eq!(mode, Err(DisplayModeError::InvalidRefreshRate));
}

#[test]
fn should_reject_nan_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let mode = DisplayMode::new(resolution, f64::NAN);

    assert_eq!(mode, Err(DisplayModeError::InvalidRefreshRate));
}

#[test]
fn should_reject_infinite_refresh_rate() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let mode = DisplayMode::new(resolution, f64::INFINITY);

    assert_eq!(mode, Err(DisplayModeError::InvalidRefreshRate));
}

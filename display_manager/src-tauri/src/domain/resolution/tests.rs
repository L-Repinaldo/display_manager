
use super::*;

#[test]
fn should_create_valid_resolution() {
    let resolution = Resolution::new(1920, 1080);

    assert!(resolution.is_ok());
}

#[test]
fn should_reject_zero_width() {
    let resolution = Resolution::new(0, 1080);

    assert_eq!(resolution, Err(ResolutionError::ZeroWidth));
}

#[test]
fn should_reject_zero_height() {
    let resolution = Resolution::new(1920, 0);

    assert_eq!(resolution, Err(ResolutionError::ZeroHeight));
}

#[test]
fn should_calculate_aspect_ratio() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    assert!((resolution.aspect_ratio() - (16.0 / 9.0)).abs() < 0.0001);
}

#[test]
fn should_prioritize_zero_width_error() {
    let resolution = Resolution::new(0, 0);

    assert_eq!(resolution, Err(ResolutionError::ZeroWidth));
}
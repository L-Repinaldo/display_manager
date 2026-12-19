
use super::*;
use crate::domain::monitor::Monitor;
use crate::domain::resolution::Resolution;

const VALID_MONITOR_JSON: &str = r#"
[
    {
        "id": 0,
        "name": "eDP-1",
        "description": "BOE 0x0757",
        "width": 1366,
        "height": 768,
        "refreshRate": 60.059,
        "scale": 1,
        "disabled": false,
        "availableModes": [
            "1366x768@60.06Hz"
        ]
    }
]
"#;

#[test]
fn should_parse_valid_monitor_json() {
    let backend = HyprlandDisplayBackend::new();

    let result = backend.parse_monitors(VALID_MONITOR_JSON);

    assert!(result.is_ok());

    let monitors = result.unwrap();

    assert_eq!(monitors.len(), 1);

    let expected = Monitor::new(
        "eDP-1".to_string(),
        Some("BOE 0x0757".to_string()),
        true,
        true,
        Some(Resolution::new(1366, 768).unwrap()),
        vec![Resolution::new(1366, 768).unwrap()],
        Some(60.059),
        Some(1.0),
    )
    .unwrap();

    assert_eq!(monitors[0], expected);
}

#[test]
fn should_reject_invalid_json() {
    let backend = HyprlandDisplayBackend::new();

    let result = backend.parse_monitors("{ invalid json }");

    assert!(result.is_err());
}

#[test]
fn should_reject_monitor_with_zero_resolution() {
    let backend = HyprlandDisplayBackend::new();

    let json = r#"
    [
        {
            "name": "HDMI-A-1",
            "width": 0,
            "height": 1080,
            "refreshRate": 60.0,
            "scale": 1.0,
            "disabled": false,
            "availableModes": []
        }
    ]
    "#;

    let result = backend.parse_monitors(json);

    assert!(result.is_err());
}

#[test]
fn should_accept_missing_optional_fields() {
    let backend = HyprlandDisplayBackend::new();

    let json = r#"
    [
        {
            "name": "HDMI-A-1",
            "width": 1920,
            "height": 1080,
            "disabled": false
        }
    ]
    "#;

    let result = backend.parse_monitors(json);

    assert!(result.is_ok());

    let monitors = result.unwrap();

    assert_eq!(monitors.len(), 1);
}

#[test]
fn should_accept_disabled_monitor_without_resolution() {
    let backend = HyprlandDisplayBackend::new();

    let json = r#"
    [
        {
            "name": "HDMI-A-1",
            "width": 0,
            "height": 0,
            "disabled": true,
            "availableModes": []
        }
    ]
    "#;

    let result = backend.parse_monitors(json);

    assert!(result.is_ok());
}

#[test]
fn should_deduplicate_available_resolutions() {
    let backend = HyprlandDisplayBackend::new();

    let json = r#"
    [
        {
            "name": "HDMI-A-1",
            "width": 1920,
            "height": 1080,
            "refreshRate": 60.0,
            "scale": 1.0,
            "disabled": false,
            "availableModes": [
                "1920x1080@60.00Hz",
                "1920x1080@59.94Hz",
                "1280x720@60.00Hz"
            ]
        }
    ]
    "#;

    let monitors = backend.parse_monitors(json).unwrap();

    let expected = Monitor::new(
        "HDMI-A-1".to_string(),
        None,
        true,
        true,
        Some(Resolution::new(1920, 1080).unwrap()),
        vec![
            Resolution::new(1920, 1080).unwrap(),
            Resolution::new(1280, 720).unwrap(),
        ],
        Some(60.0),
        Some(1.0),
    )
    .unwrap();

    assert_eq!(monitors[0], expected);
}

#[test]
fn should_parse_valid_mode_resolution() {
    let result =
        HyprlandDisplayBackend::parse_mode_resolution("1920x1080@60.00Hz");

    assert_eq!(result, Some(Resolution::new(1920, 1080).unwrap()));
}

#[test]
fn should_reject_invalid_mode_resolution() {
    assert_eq!(
        HyprlandDisplayBackend::parse_mode_resolution("invalid-mode"),
        None
    );

    assert_eq!(
        HyprlandDisplayBackend::parse_mode_resolution("1920x0@60Hz"),
        None
    );
}

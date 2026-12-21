use super::*;

use crate::domain::monitor::Monitor;

#[test]
fn should_serialize_resolution_correctly() {
    let resolution = ResolutionDto {
        width: 1920,
        height: 1080,
    };

    let json = serde_json::to_value(resolution).unwrap();

    assert_eq!(json["width"], 1920);
    assert_eq!(json["height"], 1080);
}

#[test]
fn should_convert_monitor_to_dto() {
    let resolution = Resolution::new(1920, 1080).unwrap();

    let monitor = Monitor::new(
        "HDMI-A-1".to_string(),
        Some("External Monitor".to_string()),
        true,
        true,
        Some(resolution),
        vec![resolution],
        Some(60.0),
        Some(1.0),
    )
    .unwrap();

    let dto = MonitorDto::from(&monitor);

    let json = serde_json::to_value(dto).unwrap();

    assert_eq!(json["id"], "HDMI-A-1");
    assert_eq!(json["name"], "External Monitor");
    assert_eq!(json["connected"], true);
    assert_eq!(json["enabled"], true);
    assert_eq!(json["resolution"]["width"], 1920);
    assert_eq!(json["resolution"]["height"], 1080);
    assert_eq!(json["availableResolutions"].as_array().unwrap().len(), 1);
    assert_eq!(json["refreshRate"], 60.0);
    assert_eq!(json["scale"], 1.0);
}

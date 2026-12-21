use super::*;

#[test]
fn should_create_valid_position() {
    let position = DisplayPosition::new(1920, 0);

    assert_eq!(position.x(), 1920);
    assert_eq!(position.y(), 0);
}

#[test]
fn should_accept_negative_coordinates() {
    let position = DisplayPosition::new(-1920, -1080);

    assert_eq!(position.x(), -1920);
    assert_eq!(position.y(), -1080);
}

#[test]
fn should_accept_origin_position() {
    let position = DisplayPosition::new(0, 0);

    assert_eq!(position.x(), 0);
    assert_eq!(position.y(), 0);
}


use super::*;
use crate::application::ports::display_backend::DisplayBackend;
use crate::application::ports::display_backend::DisplayBackendError;
use crate::domain::display_configuration::DisplayConfiguration;
use crate::domain::monitor::Monitor;
use crate::domain::resolution::Resolution;

struct MockDisplayBackend {
    monitors: Vec<Monitor>,
    should_fail: bool,
}

impl DisplayBackend for MockDisplayBackend {
    fn list_monitors(&self) -> Result<Vec<Monitor>, DisplayBackendError> {
        if self.should_fail {
            return Err(DisplayBackendError::new("Backend failure"));
        }

        Ok(self.monitors.clone())
    }

    fn get_configuration(
        &self,
    ) -> Result<DisplayConfiguration, DisplayBackendError> {
        unimplemented!()
    }

    fn apply_configuration(
        &self,
        _configuration: &DisplayConfiguration,
    ) -> Result<(), DisplayBackendError> {
        unimplemented!()
    }
}

fn valid_monitor() -> Monitor {
    Monitor::new(
        "HDMI-A-1".to_string(),
        Some("Dell P2422H".to_string()),
        true,
        true,
        Some(Resolution::new(1920, 1080).unwrap()),
        vec![],
        Some(60.0),
        Some(1.0),
    )
    .unwrap()
}

#[test]
fn should_return_monitors_from_backend() {
    let backend = MockDisplayBackend {
        monitors: vec![valid_monitor()],
        should_fail: false,
    };

    let result = execute(&backend);

    assert!(result.is_ok());
    assert_eq!(result.unwrap().len(), 1);
}

#[test]
fn should_return_empty_list_when_no_monitors_are_available() {
    let backend = MockDisplayBackend {
        monitors: vec![],
        should_fail: false,
    };

    let result = execute(&backend);

    assert!(result.is_ok());
    assert!(result.unwrap().is_empty());
}

#[test]
fn should_propagate_backend_error() {
    let backend = MockDisplayBackend {
        monitors: vec![],
        should_fail: true,
    };

    let result = execute(&backend);

    assert_eq!(
        result,
        Err(DisplayBackendError::new("Backend failure"))
    );
}

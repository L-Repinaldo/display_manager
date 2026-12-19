use crate::domain::display_configuration::DisplayConfiguration;
use crate::domain::monitor::Monitor;

#[derive(Debug, PartialEq, Eq)]
pub struct DisplayBackendError {
    pub message: String,
}

impl DisplayBackendError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

pub trait DisplayBackend {
    fn list_monitors(&self) -> Result<Vec<Monitor>, DisplayBackendError>;

    fn get_configuration(
        &self,
    ) -> Result<DisplayConfiguration, DisplayBackendError>;

    fn apply_configuration(
        &self,
        configuration: &DisplayConfiguration,
    ) -> Result<(), DisplayBackendError>;
}
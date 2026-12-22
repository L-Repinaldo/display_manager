use crate::application::ports::display_backend::{
    DisplayBackend,
    DisplayBackendError,
};
use crate::domain::display_configuration::DisplayConfiguration;

pub fn execute(
    backend: &impl DisplayBackend,
    configuration: &DisplayConfiguration,
) -> Result<(), DisplayBackendError> {
    backend.apply_configuration(configuration)
}
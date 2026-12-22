use crate::application::ports::display_backend::{
    DisplayBackend,
    DisplayBackendError,
};
use crate::domain::display_configuration::DisplayConfiguration;
use crate::application::ports::configuration_store::ConfigurationStore;

pub fn execute(
    backend: &impl DisplayBackend,
    writer: &impl ConfigurationStore,
    configuration: &DisplayConfiguration,
) -> Result<(), DisplayBackendError> {
    let snapshot = writer.snapshot().map_err(DisplayBackendError::new)?;
    writer.persist(configuration).map_err(DisplayBackendError::new)?;
    if let Err(error) = backend.apply_configuration(configuration) {
        let rollback = writer.restore(snapshot.as_deref());
        return Err(match rollback { Ok(()) => error, Err(restore_error) => DisplayBackendError::new(format!("{}; Lua file rollback also failed: {}", error.message, restore_error)) });
    }
    Ok(())
}

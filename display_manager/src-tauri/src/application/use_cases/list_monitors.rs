use crate::application::ports::display_backend::{
    DisplayBackend,
    DisplayBackendError,
};

use crate::domain::monitor::Monitor;

pub fn execute(
    backend: &impl DisplayBackend,
) -> Result<Vec<Monitor>, DisplayBackendError> {
    backend.list_monitors()
}

#[cfg(test)]
#[path = "list_monitors/tests.rs"]
mod tests;
use crate::domain::display_configuration::DisplayConfiguration;

pub trait ConfigurationStore {
    fn snapshot(&self) -> Result<Option<Vec<u8>>, String>;
    fn persist(&self, configuration: &DisplayConfiguration) -> Result<(), String>;
    fn restore(&self, snapshot: Option<&[u8]>) -> Result<(), String>;
}

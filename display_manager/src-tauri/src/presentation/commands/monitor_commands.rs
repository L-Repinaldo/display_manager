use crate::application::use_cases::list_monitors;
use crate::application::use_cases::apply_configuration;
use crate::domain::display_configuration::DisplayConfiguration;
use crate::infrastructure::hyprland::display_backend::HyprlandDisplayBackend;
use crate::presentation::dto::monitor_dto::{
    DisplayConfigurationDto,
    MonitorDto,
};

#[tauri::command]
pub fn get_configuration() -> Result<DisplayConfigurationDto, String> {
    use crate::application::ports::display_backend::DisplayBackend;
    let backend = HyprlandDisplayBackend::new();
    let configuration = backend.get_configuration().map_err(|error| error.message)?;
    Ok(DisplayConfigurationDto::from(&configuration))
}

#[tauri::command]
pub fn list_monitors() -> Result<Vec<MonitorDto>, String> {
    let backend = HyprlandDisplayBackend::new();

    let monitors = list_monitors::execute(&backend).map_err(|error| error.message)?;

    Ok(monitors.iter().map(MonitorDto::from).collect())
}


#[tauri::command]
pub fn apply_monitor_configuration(
    configuration: DisplayConfigurationDto,
) -> Result<(), String> {
    let configuration: DisplayConfiguration = configuration
        .try_into()?;

    let backend = HyprlandDisplayBackend::new();

    let writer = crate::infrastructure::persistence::lua_configuration_writer::LuaConfigurationWriter::default();
    apply_configuration::execute(&backend, &writer, &configuration)
        .map_err(|error| error.message)
}

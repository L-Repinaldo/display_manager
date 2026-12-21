use crate::application::use_cases::list_monitors;
use crate::infrastructure::hyprland::display_backend::HyprlandDisplayBackend;
use crate::presentation::dto::monitor_dto::MonitorDto;

#[tauri::command]
pub fn list_monitors() -> Result<Vec<MonitorDto>, String> {
    let backend = HyprlandDisplayBackend::new();

    let monitors = list_monitors::execute(&backend).map_err(|error| error.message)?;

    Ok(monitors.iter().map(MonitorDto::from).collect())
}

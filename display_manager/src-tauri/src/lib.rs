pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            presentation::commands::monitor_commands::list_monitors,
            presentation::commands::monitor_commands::apply_monitor_configuration,
            presentation::commands::monitor_commands::get_configuration
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

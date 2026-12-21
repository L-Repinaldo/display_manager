
use std::collections::HashSet;
use std::process::Command;

use display_manager_lib::application::use_cases::list_monitors;
use display_manager_lib::infrastructure::hyprland::display_backend::HyprlandDisplayBackend;

fn create_backend() -> HyprlandDisplayBackend {
    HyprlandDisplayBackend::new()
}

fn get_hyprland_monitor_ids() -> HashSet<String> {
    let output = Command::new("hyprctl")
        .args(["-j", "monitors"])
        .output()
        .expect("Failed to execute hyprctl");

    assert!(
        output.status.success(),
        "hyprctl returned an error: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let monitors: Vec<serde_json::Value> =
        serde_json::from_slice(&output.stdout)
            .expect("Failed to parse Hyprland monitor JSON");

    monitors
        .iter()
        .map(|monitor| {
            monitor["name"]
                .as_str()
                .expect("Monitor name missing")
                .to_string()
        })
        .collect()
}

#[test]
#[ignore = "Requires an active Hyprland session"]
fn should_list_monitors_from_hyprland() {
    let backend = create_backend();

    let monitors = list_monitors::execute(&backend)
        .expect("Failed to retrieve monitors");

    assert!(
        !monitors.is_empty(),
        "Expected at least one monitor"
    );
}

#[test]
#[ignore = "Requires an active Hyprland session"]
fn should_match_hyprland_monitor_count() {
    let backend = create_backend();

    let expected_ids = get_hyprland_monitor_ids();

    let monitors = list_monitors::execute(&backend)
        .expect("Failed to retrieve monitors");

    assert_eq!(
        monitors.len(),
        expected_ids.len(),
        "Backend returned a different number of monitors than Hyprland"
    );
}

#[test]
#[ignore = "Requires an active Hyprland session"]
fn should_return_the_same_monitors_on_repeated_queries() {
    let backend = create_backend();

    let first_query = list_monitors::execute(&backend)
        .expect("First monitor query failed");

    let second_query = list_monitors::execute(&backend)
        .expect("Second monitor query failed");

    assert_eq!(
        first_query,
        second_query,
        "Monitor state changed between consecutive queries"
    );
}

#[test]
#[ignore = "Requires an active Hyprland session"]
fn should_return_valid_hyprland_json() {
    let ids = get_hyprland_monitor_ids();

    assert!(
        !ids.is_empty(),
        "Hyprland returned no monitor IDs"
    );
}

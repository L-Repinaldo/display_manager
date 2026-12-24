use serde::Serialize;
use std::{env, path::{Path, PathBuf}, process::Command};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDto {
    pub id: String,
    pub connected: bool,
    pub resolution: Option<String>,
    #[serde(rename = "refreshRate")]
    pub refresh_rate: Option<f64>,
}

fn executable_directory(executable: &Path) -> Result<PathBuf, String> {
    let resolved = executable.canonicalize().unwrap_or_else(|_| executable.to_path_buf());
    resolved.parent().map(Path::to_path_buf).ok_or_else(|| format!("Executável sem diretório pai: {}", resolved.display()))
}

fn installed_paths() -> Result<(PathBuf, PathBuf), String> {
    let executable = env::current_exe().map_err(|e| format!("Não foi possível localizar o executável: {e}"))?;
    let directory = executable_directory(&executable)?;
    Ok((directory.join("display-mode.sh"), directory.join("display-manager.lua")))
}

fn run_script(args: &[String]) -> Result<String, String> {
    let (script, _) = installed_paths()?;
    if !script.is_file() { return Err(format!("Script Bash não encontrado: {}", script.display())); }
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::metadata(&script).map_err(|e| format!("Não foi possível ler permissões do script: {e}"))?.permissions();
        if permissions.mode() & 0o111 == 0 { return Err(format!("Script Bash sem permissão de execução: {}", script.display())); }
    }
    let output = execute(&script, args)?;
    if !output.status.success() { return Err(format!("Script falhou ({:?}): {}", output.status.code(), String::from_utf8_lossy(&output.stderr).trim())); }
    String::from_utf8(output.stdout).map_err(|e| format!("Saída inválida do script: {e}"))
}

fn execute(program: &Path, args: &[String]) -> Result<std::process::Output, String> {
    Command::new(program).args(args).output().map_err(|e| format!("Não foi possível iniciar {}: {e}", program.display()))
}

fn reload_with(program: &Path) -> Result<(), String> {
    let output = Command::new(program).arg("reload").output().map_err(|e| format!("Não foi possível iniciar hyprctl reload: {e}"))?;
    if output.status.success() { Ok(()) }
    else { Err(format!("hyprctl reload falhou ({:?}): {}", output.status.code(), String::from_utf8_lossy(&output.stderr).trim())) }
}

#[tauri::command]
pub fn list_monitors() -> Result<Vec<MonitorDto>, String> {
    let json = run_script(&["list".into()])?;
    let values: Vec<serde_json::Value> = serde_json::from_str(&json).map_err(|e| format!("JSON de monitores inválido: {e}"))?;
    let mut monitors = Vec::new();
    for value in values {
        let id = value["name"].as_str().ok_or("Monitor sem nome")?.to_owned();
        let connected = !value["disabled"].as_bool().unwrap_or(false);
        let resolution = if connected { Some(format!("{} × {}", value["width"].as_u64().ok_or("Largura inválida")?, value["height"].as_u64().ok_or("Altura inválida")?)) } else { None };
        let refresh_rate = value["refreshRate"].as_f64();
        monitors.push(MonitorDto { id, connected, resolution, refresh_rate });
    }
    if monitors.is_empty() { return Err("Nenhum monitor foi encontrado".into()); }
    Ok(monitors)
}

#[tauri::command]
pub fn generate_configuration(mode: String, source: Option<String>) -> Result<String, String> {
    if !matches!(mode.as_str(), "extend" | "mirror") { return Err("Modo inválido".into()); }
    let source = source.unwrap_or_default();
    if mode == "mirror" && source.trim().is_empty() { return Err("Selecione o monitor de origem".into()); }
    let (_, destination) = installed_paths()?;
    let result = run_script(&["generate".into(), mode, source, destination.to_string_lossy().into_owned()])?;
    if result.trim() != destination.to_string_lossy() { return Err(format!("Script confirmou destino inesperado: {}", result.trim())); }
    if !destination.is_file() { return Err(format!("Script terminou sem criar {}", destination.display())); }
    reload_with(Path::new("hyprctl")).map_err(|e| format!("Arquivo gerado em {}, mas o reload falhou: {e}", destination.display()))?;
    Ok(format!("{} (Hyprland recarregado)", destination.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolves_parent_of_canonical_executable() {
        let path = Path::new("/opt/display-manager/display-manager");
        assert_eq!(executable_directory(path).unwrap(), PathBuf::from("/opt/display-manager"));
    }
    #[test]
    fn path_resolution_does_not_use_build_manifest_directory() {
        let source = include_str!("monitor_commands.rs");
        let production = source.split("#[cfg(test)]").next().unwrap();
        assert!(!production.contains("CARGO_MANIFEST_DIR"));
        assert!(production.contains("display-mode.sh"));
        assert!(production.contains("display-manager.lua"));
        assert!(!production.contains("output_path"));
    }
    #[test]
    fn installed_paths_are_siblings_of_the_executable() {
        let (script, output) = installed_paths().unwrap();
        assert_eq!(script.parent(), output.parent());
        assert_eq!(script.file_name().unwrap(), "display-mode.sh");
        assert_eq!(output.file_name().unwrap(), "display-manager.lua");
    }
    #[cfg(unix)]
    #[test]
    fn process_receives_arguments_separately_and_reports_nonzero_status() {
        use std::{fs, os::unix::fs::PermissionsExt};
        let script = env::temp_dir().join(format!("dm-args-{}", std::process::id()));
        fs::write(&script, r##"#!/bin/sh
printf '%s\n' "$#" "$1" "$2"
"##).unwrap();
        let mut permissions = fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).unwrap();
        let result = execute(&script, &["arg one".into(), "arg-two".into()]).unwrap();
        assert!(result.status.success());
        assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "2\narg one\narg-two");
        fs::write(&script, "#!/bin/sh\necho failure >&2\nexit 7\n").unwrap();
        let failed = execute(&script, &[]).unwrap();
        assert_eq!(failed.status.code(), Some(7));
        assert!(String::from_utf8_lossy(&failed.stderr).contains("failure"));
        let _ = fs::remove_file(script);
    }
    #[cfg(unix)]
    #[test]
    fn reload_failure_is_reported_separately() {
        use std::{fs, os::unix::fs::PermissionsExt};
        let script = env::temp_dir().join(format!("dm-reload-{}", std::process::id()));
        fs::write(&script, "#!/bin/sh\necho reload-denied >&2\nexit 9\n").unwrap();
        let mut permissions = fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).unwrap();
        let error = reload_with(&script).unwrap_err();
        assert!(error.contains("reload falhou"));
        assert!(error.contains("reload-denied"));
        let _ = fs::remove_file(script);
    }
}

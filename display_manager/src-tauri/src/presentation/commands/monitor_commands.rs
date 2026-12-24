use serde::Serialize;
use std::{path::PathBuf, process::Command};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDto {
    pub id: String,
    pub connected: bool,
    pub resolution: Option<String>,
    #[serde(rename = "refreshRate")]
    pub refresh_rate: Option<f64>,
}

fn run_script(args: &[String]) -> Result<String, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../scripts/display-mode.sh");
    let output = Command::new("bash").arg(path).args(args).output().map_err(|e| format!("Não foi possível iniciar Bash: {e}"))?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()); }
    String::from_utf8(output.stdout).map_err(|e| format!("Resposta inválida do script: {e}"))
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
pub fn generate_configuration(mode: String, source: Option<String>, output_path: String) -> Result<String, String> {
    if !matches!(mode.as_str(), "extend" | "mirror") { return Err("Modo inválido".into()); }
    if output_path.trim().is_empty() { return Err("Caminho de saída obrigatório".into()); }
    let source = source.unwrap_or_default();
    if mode == "mirror" && source.trim().is_empty() { return Err("Selecione o monitor de origem".into()); }
    let result = run_script(&["generate".into(), mode, source, output_path])?;
    Ok(result.trim().to_owned())
}

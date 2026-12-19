
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HyprlandMonitor {
    pub name: String,
    pub description: Option<String>,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: Option<f64>,
    pub scale: Option<f64>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub available_modes: Vec<String>,
}

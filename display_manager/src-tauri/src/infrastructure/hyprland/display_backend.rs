use std::process::Command;
use crate::application::ports::display_backend::{DisplayBackend, DisplayBackendError};
use crate::domain::{monitor::Monitor, resolution::Resolution};
use super::models::HyprlandMonitor;

pub struct HyprlandDisplayBackend;
impl Default for HyprlandDisplayBackend { fn default()->Self{Self::new()} }
impl HyprlandDisplayBackend {
    pub fn new()->Self{Self}
    fn execute(&self,args:&[&str])->Result<String,DisplayBackendError>{
        let output=Command::new("hyprctl").args(args).output().map_err(|e|DisplayBackendError::new(format!("Falha ao executar hyprctl: {e}")))?;
        if !output.status.success(){return Err(DisplayBackendError::new(String::from_utf8_lossy(&output.stderr).trim().to_owned()));}
        String::from_utf8(output.stdout).map_err(|e|DisplayBackendError::new(format!("Resposta inválida do Hyprland: {e}")))
    }
    fn parse_mode(mode:&str)->Option<Resolution>{let (dimensions,_)=mode.split_once('@')?;let(w,h)=dimensions.split_once('x')?;Resolution::new(w.parse().ok()?,h.parse().ok()?).ok()}
    fn parse_monitors(&self,json:&str)->Result<Vec<Monitor>,DisplayBackendError>{
        let raw:Vec<HyprlandMonitor>=serde_json::from_str(json).map_err(|e|DisplayBackendError::new(format!("JSON de monitores inválido: {e}")))?;
        raw.into_iter().map(|m|{let enabled=!m.disabled;let resolution=if enabled{Some(Resolution::new(m.width,m.height).map_err(|e|DisplayBackendError::new(format!("Resolução inválida: {e:?}")))?)}else{None};let available=m.available_modes.iter().filter_map(|v|Self::parse_mode(v)).fold(Vec::new(),|mut out,r|{if !out.contains(&r){out.push(r)}out});Monitor::new(m.name,m.description,true,enabled,resolution,available,m.refresh_rate,m.scale).map_err(|e|DisplayBackendError::new(format!("Monitor inválido: {e:?}")))}).collect()
    }
}
impl DisplayBackend for HyprlandDisplayBackend {
    fn list_monitors(&self)->Result<Vec<Monitor>,DisplayBackendError>{self.parse_monitors(&self.execute(&["-j","monitors","all"])?)}
}
#[cfg(test)]
#[path="display_backend/tests.rs"]
mod tests;

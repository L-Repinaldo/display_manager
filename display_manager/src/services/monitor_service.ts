
import { invoke } from "@tauri-apps/api/core";

import type { Monitor } from "../types/monitor";
import type { DisplayConfiguration } from "../types/configuration";

export async function listMonitors(): Promise<Monitor[]> {
  return invoke<Monitor[]>("list_monitors");
}

export async function getConfiguration(): Promise<DisplayConfiguration> {
  return invoke<DisplayConfiguration>("get_configuration");
}

export async function applyConfiguration(
  configuration: DisplayConfiguration
): Promise<void> {
  await invoke("apply_monitor_configuration", {
    configuration,
  });
} 

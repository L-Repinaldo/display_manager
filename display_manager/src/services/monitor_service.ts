import { invoke } from "@tauri-apps/api/core";

export interface Monitor { id: string; connected: boolean; resolution: string | null; refreshRate: number | null }
export async function listMonitors(): Promise<Monitor[]> { return invoke("list_monitors"); }
export async function generateConfiguration(mode: "extend" | "mirror", source: string, outputPath: string): Promise<string> {
  return invoke("generate_configuration", { mode, source: mode === "mirror" ? source : null, outputPath });
}

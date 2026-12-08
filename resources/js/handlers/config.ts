import { invoke } from "@tauri-apps/api/core";

export type ConfigEntry = {
  key: string;
  value: string;
  default: string;
  source: "env" | "saved" | "default";
  pending: string | null;
};

export const show = () => invoke<ConfigEntry[]>("config_show");
/** An empty value goes back to the default. Checked before saving; applies after a restart. */
export const update = (input: { key: string; value: string }) => invoke<ConfigEntry[]>("config_update", { input });
export const restart = () => invoke<void>("app_restart");

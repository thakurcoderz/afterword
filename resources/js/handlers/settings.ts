import { invoke } from "@tauri-apps/api/core";

import type { PromptSetting } from "./prompts";

export type Settings = { model: string; prompts: PromptSetting[]; installed_clis: string[] };

export const show = () => invoke<Settings>("settings_show");
export const update = (input: { model: string }) => invoke<Settings>("settings_update", { input });

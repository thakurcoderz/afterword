import { invoke } from "@tauri-apps/api/core";

export type PromptSetting = { generator: string; prompt: string; built_in: string; is_custom: boolean; enabled: boolean };

export const update = (input: { generator: string; prompt?: string; enabled?: boolean }) =>
  invoke<PromptSetting>("prompts_update", { input });
/** Goes back to the built-in prompt. */
export const destroy = (generator: string) => invoke<PromptSetting>("prompts_destroy", { generator });

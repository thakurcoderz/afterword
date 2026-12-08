import { invoke } from "@tauri-apps/api/core";

/** Model settings a CLI offers right now, its own default first. Runs the CLI, so it can take a few seconds. */
export const index = (cli: string) => invoke<string[]>("models_index", { cli });

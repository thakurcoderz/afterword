import { invoke } from "@tauri-apps/api/core";

import type { GeneratorRun } from "./meetings";

export type RunResult = { run: GeneratorRun; generated: boolean };

/** Runs every generator with the saved model; this sends the transcript to that model. */
export const store = (id: string, force = false) => invoke<RunResult[]>("generator_runs_store", { id, force });

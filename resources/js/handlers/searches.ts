import { invoke } from "@tauri-apps/api/core";

export type TranscriptHit = { meeting_id: string; start_ms: number; speaker: "You" | "Them"; text: string };

export const index = (query: string) => invoke<TranscriptHit[]>("searches_index", { query });

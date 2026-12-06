import { invoke } from "@tauri-apps/api/core";

export type Chapter = { title: string; summary: string | null; start_ms: number };
export type Meeting = {
  id: string;
  title: string;
  status: string;
  created_at_ms: number;
  ended_at_ms: number | null;
  duration_ms: number | null;
  app: string | null;
  notes: { title: string | null; summary: string | null } | null;
  chapters: Chapter[];
};
export type MeetingRow = Meeting & { generators: string[]; display_title: string };
export type GeneratorRun = {
  id: number;
  meeting_id: string;
  generator: string;
  model: string;
  transcript_sha256: string;
  output: unknown;
};
export type MeetingDetail = { meeting: Meeting; display_title: string; runs: GeneratorRun[] };

export const index = () => invoke<MeetingRow[]>("meetings_index");
export const show = (id: string) => invoke<MeetingDetail>("meetings_show", { id });

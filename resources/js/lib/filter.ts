import type { MeetingRow } from "@/handlers/meetings";

export type Filter = { source: string | null; outputs: "any" | "none" | "some" };

export const noFilter: Filter = { source: null, outputs: "any" };

export function matches(filter: Filter, row: MeetingRow): boolean {
  if (filter.source && row.app !== filter.source) return false;
  if (filter.outputs === "none") return row.generators.length === 0;
  if (filter.outputs === "some") return row.generators.length > 0;
  return true;
}

export function isActive(filter: Filter): boolean {
  return filter.source !== null || filter.outputs !== "any";
}

export function describe(filter: Filter): string {
  const outputs = { any: null, none: "Not run yet", some: "Already run" }[filter.outputs];
  return [filter.source, outputs].filter(Boolean).join(" · ");
}

/** The agent CLIs a run can go through, and how a model setting (`haiku`, `codex`, `agy:gemini-…`) maps onto them. */
export const CLIS = [
  { id: "claude", label: "Claude Code", vendor: "Anthropic" },
  { id: "codex", label: "Codex", vendor: "OpenAI" },
  { id: "agy", label: "Antigravity (agy)", vendor: "Google" },
  { id: "grok", label: "Grok", vendor: "xAI" },
] as const;

export type CliId = (typeof CLIS)[number]["id"];

const isCli = (id: string): id is CliId => CLIS.some((c) => c.id === id);

/** Mirrors `Cli::parse`: a bare CLI id, `<cli>:<model>`, or anything else as a Claude model. */
export function cliOf(engine: string): CliId {
  const prefix = engine.split(":")[0];
  return isCli(prefix) ? prefix : "claude";
}

export function cli(id: CliId) {
  return CLIS.find((c) => c.id === id)!;
}

/** "Default" for a bare CLI id; the model part otherwise. */
export function modelLabel(engine: string): string {
  if (isCli(engine)) return "Default";
  return engine.includes(":") ? engine.slice(engine.indexOf(":") + 1) : engine;
}

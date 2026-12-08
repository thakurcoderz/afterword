/** What a run can go through, and how a model setting (`haiku`, `codex`, `ollama:llama3.2:3b`) maps onto it.
 * `vendor` is who receives the transcript; null means it stays on this Mac. */
export const CLIS = [
  { id: "claude", label: "Claude Code", vendor: "Anthropic" },
  { id: "codex", label: "Codex", vendor: "OpenAI" },
  { id: "agy", label: "Antigravity (agy)", vendor: "Google" },
  { id: "grok", label: "Grok", vendor: "xAI" },
  { id: "ollama", label: "Ollama (local)", vendor: null },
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

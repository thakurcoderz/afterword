import { ArrowLeft, BookOpen, Check, Cpu, FileText, FolderOpen, Plug, RotateCcw, SlidersHorizontal } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";

import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { Switch } from "@/components/ui/switch";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Textarea } from "@/components/ui/textarea";
import * as configHandlers from "@/handlers/config";
import type { ConfigEntry } from "@/handlers/config";
import * as mcp from "@/handlers/mcp";
import * as models from "@/handlers/models";
import type { McpSetup } from "@/handlers/mcp";
import * as prompts from "@/handlers/prompts";
import type { PromptSetting } from "@/handlers/prompts";
import * as settings from "@/handlers/settings";
import type { Settings as SettingsData } from "@/handlers/settings";
import { CLIS, type CliId, cli, cliOf, modelLabel } from "@/lib/engines";
import { cn } from "@/lib/utils";

const LABELS: Record<string, string> = { summary: "Summary", actions: "Action items", email: "Follow-up email", worklog: "Worklog" };

const SECTIONS = [
  { id: "model", label: "Model", icon: Cpu },
  { id: "prompts", label: "Prompts", icon: FileText },
  { id: "configuration", label: "Configuration", icon: SlidersHorizontal },
  { id: "mcp", label: "MCP", icon: Plug },
  { id: "docs", label: "Docs", icon: BookOpen },
] as const;

type Section = (typeof SECTIONS)[number]["id"];

export default function Settings({ onClose }: { onClose: () => void }) {
  const [section, setSection] = useState<Section>("model");
  const [data, setData] = useState<SettingsData | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    settings.show().then(setData, setError);
  }, []);

  async function changeModel(model: string) {
    setError(null);
    settings.update({ model }).then(setData, (e) => setError(String(e)));
  }

  return (
    <div className="flex h-screen max-[759px]:flex-col">
      {/* Under 760px the sidebar becomes a row of tabs across the top, like the meetings screen's top bar. */}
      <aside className="flex w-[200px] shrink-0 flex-col border-r bg-sidebar max-[759px]:w-full max-[759px]:flex-row max-[759px]:items-center max-[759px]:border-r-0 max-[759px]:border-b">
        <header className="flex h-12 items-center gap-1 px-2">
          <Button variant="ghost" size="icon-sm" aria-label="Back to meetings" onClick={onClose}>
            <ArrowLeft />
          </Button>
          <h1 className="font-semibold">Settings</h1>
        </header>
        <nav className="flex flex-col gap-0.5 px-2 max-[759px]:flex-row" aria-label="Settings sections">
          {SECTIONS.map(({ id, label, icon: Icon }) => (
            <button
              key={id}
              onClick={() => setSection(id)}
              aria-current={section === id}
              className={cn(
                "flex h-7 items-center gap-2 rounded-md px-2 text-left outline-none hover:bg-background focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 [&_svg]:text-muted-foreground",
                section === id && "bg-sidebar-accent font-medium text-sidebar-accent-foreground hover:bg-sidebar-accent [&_svg]:text-sidebar-accent-foreground",
              )}
            >
              <Icon strokeWidth={1.5} />
              {label}
            </button>
          ))}
        </nav>
      </aside>

      <main className="min-w-0 flex-1 overflow-y-auto">
        <div className="mx-auto max-w-[720px] px-6 py-6">
          {error && <p className="mb-4 rounded-lg border border-destructive/30 px-3 py-2 text-destructive">{error}</p>}

          {section === "model" && data && <ModelPane data={data} onChange={changeModel} onError={setError} />}

          {section === "prompts" && data && (
            <Pane title="Prompts">
              <p className="mb-6 text-muted-foreground">
                Run uses the generators switched on here. Each one that reads the transcript sends it to the model.
              </p>
              {data.prompts.map((p) => (
                <PromptEditor key={p.generator} setting={p} onError={setError} />
              ))}
            </Pane>
          )}

          {section === "configuration" && <ConfigPane onError={setError} />}
          {section === "mcp" && <McpPane onError={setError} />}
          {section === "docs" && <DocsPane />}
        </div>
      </main>
    </div>
  );
}

function ModelPane({ data, onChange, onError }: { data: SettingsData; onChange: (model: string) => void; onError: (e: string) => void }) {
  const current = cliOf(data.model);
  const [options, setOptions] = useState<string[] | null>(null);

  // Asked of the CLI itself each time, so new models appear without an Afterword release.
  useEffect(() => {
    setOptions(null);
    models.index(current).then(setOptions, (e) => {
      setOptions([current]);
      onError(String(e));
    });
  }, [current, onError]);

  const installed = (id: CliId) => data.installed_clis.includes(id);

  // Every CLI has its own default model except Ollama, which can only run what has been pulled.
  async function switchCli(id: string) {
    if (id !== "ollama") return onChange(id);
    try {
      const pulled = await models.index("ollama");
      if (pulled.length > 0) onChange(pulled[0]);
      else onError("Ollama has no models yet. Pull one first, e.g. `ollama pull llama3.2`.");
    } catch (e) {
      onError(String(e));
    }
  }

  return (
    <Pane title="Model">
      <div className="flex flex-wrap gap-4">
        <div>
          <label className="mb-1 block text-xs font-medium text-muted-foreground" htmlFor="cli">
            CLI
          </label>
          {/* Switching CLI starts on its own default model, which every CLI has. */}
          <Select value={current} onValueChange={switchCli}>
            <SelectTrigger id="cli" size="sm" className="w-52">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {CLIS.map((c) => (
                <SelectItem key={c.id} value={c.id} disabled={!installed(c.id)}>
                  {c.label}
                  {!installed(c.id) && <span className="ml-2 text-muted-foreground">not installed</span>}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <div>
          <label className="mb-1 block text-xs font-medium text-muted-foreground" htmlFor="model">
            Model
          </label>
          <Select value={data.model} onValueChange={onChange} disabled={!options}>
            <SelectTrigger id="model" size="sm" className="w-72 max-w-full font-mono">
              {options ? <SelectValue /> : <span className="font-sans text-muted-foreground">Asking {cli(current).label}…</span>}
            </SelectTrigger>
            <SelectContent>
              {[...new Set([data.model, ...(options ?? [])])].map((id) => (
                <SelectItem key={id} value={id} className="font-mono">
                  {modelLabel(id) === "Default" ? (
                    <span className="font-sans">
                      Default <span className="text-muted-foreground">{cli(current).label}'s own setting</span>
                    </span>
                  ) : (
                    modelLabel(id)
                  )}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      </div>
      {cli(current).vendor ? (
        <p className="mt-3 text-[12px] text-cloud">
          {cli(current).label} sends the transcript to {cli(current).vendor}. It uses your own sign-in to that CLI.
        </p>
      ) : (
        <p className="mt-3 text-[12px] text-local">
          Ollama runs the model on this Mac: the transcript doesn't leave it. Pull models with `ollama pull &lt;model&gt;`.
          Small local models miss more than cloud ones.
        </p>
      )}
    </Pane>
  );
}

const CONFIG: { key: string; label: string; hint: string; pick?: "folder" | "file"; placeholder?: string }[] = [
  {
    key: "database_url",
    label: "Database",
    hint: "Where outputs and settings are stored. Leave empty for a local SQLite file; or a Postgres URL.",
    placeholder: "postgres://user:password@127.0.0.1:5432/afterword",
  },
  { key: "hex_dir", label: "Hex meetings folder", hint: "Where Hex records meetings. Afterword only reads it.", pick: "folder" },
  { key: "output_dir", label: "Output folder", hint: "Where each meeting's JSON outputs are written.", pick: "folder" },
  { key: "claude_bin", label: "Claude Code CLI", hint: "The claude executable.", pick: "file" },
  { key: "codex_bin", label: "Codex CLI", hint: "The codex executable.", pick: "file" },
  { key: "agy_bin", label: "Antigravity CLI", hint: "The agy executable.", pick: "file" },
  { key: "grok_bin", label: "Grok CLI", hint: "The grok executable.", pick: "file" },
  {
    key: "ollama_url",
    label: "Ollama address",
    hint: "Where Ollama's API listens. Pointing it at another machine sends transcripts there.",
  },
];

const ENV_VARS: Record<string, string> = {
  database_url: "AFTERWORD_DATABASE_URL",
  hex_dir: "AFTERWORD_HEX_DIR",
  output_dir: "AFTERWORD_OUTPUT_DIR",
  claude_bin: "AFTERWORD_CLAUDE_BIN",
  codex_bin: "AFTERWORD_CODEX_BIN",
  agy_bin: "AFTERWORD_AGY_BIN",
  grok_bin: "AFTERWORD_GROK_BIN",
  ollama_url: "AFTERWORD_OLLAMA_URL",
};

function ConfigPane({ onError }: { onError: (e: string) => void }) {
  const [entries, setEntries] = useState<ConfigEntry[] | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  useEffect(() => {
    configHandlers.show().then(setEntries, (e) => onError(String(e)));
  }, [onError]);

  async function save(key: string, value: string) {
    setBusy(key);
    try {
      setEntries(await configHandlers.update({ key, value }));
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(null);
    }
  }

  if (!entries) return null;
  const pending = entries.some((e) => e.pending !== null);

  return (
    <Pane title="Configuration">
      <p className="mb-4 text-muted-foreground">
        Each value starts at its default. Changes are checked, saved to ~/Library/Application Support/afterword/config.json, and
        used after a restart.
      </p>
      {pending && (
        <div className="mb-6 flex items-center gap-3 rounded-lg border bg-card px-3 py-2">
          <p className="mr-auto">Restart Afterword to use the new configuration.</p>
          <Button size="sm" onClick={() => configHandlers.restart()}>
            <RotateCcw />
            Restart now
          </Button>
        </div>
      )}
      <div className="flex flex-col gap-6">
        {CONFIG.map((c) => {
          const entry = entries.find((e) => e.key === c.key);
          return entry && <ConfigField key={c.key} field={c} entry={entry} busy={busy === c.key} onSave={(v) => save(c.key, v)} />;
        })}
      </div>
    </Pane>
  );
}

function ConfigField({
  field,
  entry,
  busy,
  onSave,
}: {
  field: (typeof CONFIG)[number];
  entry: ConfigEntry;
  busy: boolean;
  onSave: (value: string) => void;
}) {
  // A hidden password can't be edited in place, so a database URL is always typed fresh.
  const editable = (v: string) => (v.includes("•••") ? "" : v);
  const [draft, setDraft] = useState(editable(entry.pending ?? entry.value));
  useEffect(() => setDraft(editable(entry.pending ?? entry.value)), [entry.pending, entry.value]);
  const locked = entry.source === "env";
  const id = `config-${field.key}`;

  async function pick() {
    const chosen = await openDialog({ directory: field.pick === "folder", multiple: false, defaultPath: entry.value });
    if (typeof chosen === "string") onSave(chosen);
  }

  return (
    <div>
      <div className="mb-1 flex items-baseline gap-2">
        <label className="font-medium" htmlFor={id}>
          {field.label}
        </label>
        <span className="text-[12px] text-muted-foreground">
          {locked ? `Set by ${ENV_VARS[field.key]}` : entry.source === "saved" ? "Custom" : "Default"}
        </span>
      </div>
      <p className="mb-1.5 text-[12px] text-muted-foreground">{field.hint}</p>
      <div className="flex gap-2">
        <Input
          id={id}
          value={draft}
          placeholder={field.placeholder ?? entry.default}
          disabled={locked || busy}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && onSave(draft)}
          className="selectable h-7 font-mono text-[12px]"
        />
        {field.pick && (
          <Button variant="outline" size="sm" disabled={locked || busy} onClick={pick}>
            <FolderOpen />
            Choose…
          </Button>
        )}
        <Button
          variant="outline"
          size="sm"
          disabled={locked || busy || draft.trim() === editable(entry.pending ?? entry.value)}
          onClick={() => onSave(draft)}
        >
          {busy ? "Checking…" : "Save"}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          disabled={locked || busy || entry.source !== "saved"}
          onClick={() => onSave("")}
          title={`Default: ${entry.default}`}
        >
          Reset
        </Button>
      </div>
      <p className="mt-1 truncate font-mono text-[11.5px] text-muted-foreground" title={entry.value}>
        In use: {entry.value}
        {entry.pending && <span className="text-primary"> → after restart: {entry.pending}</span>}
      </p>
    </div>
  );
}

function Pane({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <h2 className="mb-4 text-[20px] font-semibold tracking-[-0.01em]">{title}</h2>
      {children}
    </section>
  );
}

function Snippet({ text, label }: { text: string; label?: string }) {
  return (
    <div className="relative">
      <pre className="selectable overflow-x-auto rounded-lg border bg-muted px-3 py-2.5 pr-24 font-mono text-[12px] leading-[1.55]">
        {text}
      </pre>
      <div className="absolute top-1.5 right-1.5">
        <CopyButton text={text} label={label} quiet />
      </div>
    </div>
  );
}

const TOOLS = [
  ["list_meetings", "Meetings, newest first, with the generators that already ran."],
  ["meeting_outputs", "The stored summary, action items, email and worklog as Markdown. Never calls the model."],
  ["run_generators", "Generates outputs for a meeting. Sends its transcript to the configured Claude model."],
];

function McpPane({ onError }: { onError: (e: string) => void }) {
  const [setup, setSetup] = useState<McpSetup | null>(null);
  const [adding, setAdding] = useState(false);

  useEffect(() => {
    mcp.show().then(setSetup, (e) => onError(String(e)));
  }, [onError]);

  async function add() {
    setAdding(true);
    try {
      setSetup(await mcp.store());
    } catch (e) {
      onError(String(e));
    } finally {
      setAdding(false);
    }
  }

  if (!setup) return null;
  const { command, claude_code } = setup;
  const added = claude_code === command;
  const server = (args: string) => `"afterword": {\n      ${args}\n    }`;
  const json = (root: string) =>
    `{\n  "${root}": {\n    ${server(`"command": "${command}",\n      "args": ["mcp"]`)}\n  }\n}`;
  const clients = [
    { id: "desktop", label: "Claude Desktop", file: "~/Library/Application Support/Claude/claude_desktop_config.json", text: json("mcpServers") },
    { id: "cursor", label: "Cursor", file: "~/.cursor/mcp.json, or .cursor/mcp.json in a project", text: json("mcpServers") },
    { id: "vscode", label: "VS Code", file: ".vscode/mcp.json", text: json("servers") },
    {
      id: "zed",
      label: "Zed",
      file: "Zed settings.json",
      text: `{\n  "context_servers": {\n    "afterword": {\n      "command": { "path": "${command}", "args": ["mcp"] }\n    }\n  }\n}`,
    },
  ];

  return (
    <Pane title="MCP">
      <p className="mb-6 text-muted-foreground">
        AI agents like Claude Code, Cursor and VS Code can read your meetings and outputs through Afterword's MCP server. The
        client starts this app's binary with <code className="font-mono text-[12px]">mcp</code>; the app doesn't need to be open.
      </p>

      <h3 className="mb-1 text-base">Claude Code</h3>
      <div className="mb-3 flex flex-wrap items-center gap-3">
        <Button size="sm" disabled={added || adding} onClick={add}>
          {added ? <Check /> : <Plug />}
          {added ? "Added to Claude Code" : adding ? "Adding…" : claude_code ? "Point Claude Code at this app" : "Add to Claude Code"}
        </Button>
        <span className="text-[12px] text-muted-foreground">
          {added
            ? "Available in every project. Start a new session to load it."
            : claude_code
              ? `Claude Code currently runs ${claude_code}`
              : "Adds it at user scope, for every project."}
        </span>
      </div>
      <p className="mb-1 text-xs font-medium text-muted-foreground">Or run it yourself</p>
      <Snippet text={`claude mcp add -s user afterword -- '${command}' mcp`} />

      <h3 className="mt-8 mb-1 text-base">Other clients</h3>
      <Tabs defaultValue="desktop">
        <TabsList variant="line">
          {clients.map((c) => (
            <TabsTrigger key={c.id} value={c.id}>
              {c.label}
            </TabsTrigger>
          ))}
        </TabsList>
        {clients.map((c) => (
          <TabsContent key={c.id} value={c.id}>
            <p className="mb-1 text-xs font-medium text-muted-foreground">{c.file}</p>
            <Snippet text={c.text} />
          </TabsContent>
        ))}
      </Tabs>

      <h3 className="mt-8 mb-2 text-base">Tools</h3>
      <dl className="flex flex-col gap-2">
        {TOOLS.map(([name, description]) => (
          <div key={name}>
            <dt className="font-mono text-[12px] font-medium">{name}</dt>
            <dd className="text-muted-foreground">{description}</dd>
          </div>
        ))}
      </dl>
      <p className="mt-3 text-[12px] text-cloud">run_generators sends the meeting's transcript to Anthropic.</p>
    </Pane>
  );
}

const CLI = `afterword list                                 # meetings, newest first
afterword run <meeting-id>                     # the enabled generators
afterword run <meeting-id> --gen summary,actions
afterword run <meeting-id> --model codex --force   # or sonnet, ollama:llama3.2:3b…
afterword model [<id>]                         # show or save the default model
afterword prompt actions [--set file | --reset]
afterword prompt email --enable                # or --disable
afterword mcp                                  # MCP server over stdio`;

const ENV = [
  ["AFTERWORD_HEX_DIR", "~/Library/Application Support/hex/meetings"],
  ["AFTERWORD_OUTPUT_DIR", "~/Library/Application Support/afterword"],
  ["AFTERWORD_DATABASE_URL", "a local SQLite file, or a postgres:// URL"],
  ["AFTERWORD_OLLAMA_URL", "http://127.0.0.1:11434"],
  ["AFTERWORD_MODEL", "claude-haiku-5-5, until a model is saved here"],
  ["AFTERWORD_CLAUDE_BIN, _CODEX_BIN, _AGY_BIN, _GROK_BIN", "each CLI on PATH, then ~/.local/bin, /opt/homebrew/bin, /usr/local/bin"],
];

function DocsPane() {
  return (
    <Pane title="Docs">
      <div className="flex flex-col gap-8 [&_h3]:mb-2 [&_h3]:text-base [&_li]:mb-1 [&_p]:mb-2">
        <section>
          <h3>What Afterword does</h3>
          <p>It reads the meetings Hex records on this Mac and turns each transcript into:</p>
          <ul className="list-disc pl-5">
            <li><strong className="font-medium">Summary</strong>: overview, key points, decisions, open questions and topic sections.</li>
            <li><strong className="font-medium">Action items</strong>: split into mine and theirs, with owners and due dates when said.</li>
            <li><strong className="font-medium">Follow-up email</strong>: a short recap draft, ready to paste.</li>
            <li><strong className="font-medium">Worklog</strong>: 3–5 lines for your daily log.</li>
          </ul>
          <p className="text-muted-foreground">Every point carries a timestamp, so you can check it against the transcript.</p>
        </section>

        <section>
          <h3>Privacy</h3>
          <ul className="list-disc pl-5">
            <li>Hex's folder is only ever read. Nothing there is written, moved or deleted.</li>
            <li>Outputs stay where Configuration points: JSON files in the output folder, and a local SQLite file or your Postgres.</li>
            <li className="text-cloud">Running a generator sends that meeting's transcript to the vendor of the CLI picked in Model (Anthropic, OpenAI, Google or xAI). Nothing is sent until you press Run.</li>
            <li className="text-local">Pick Ollama in Model to keep it on this Mac: the model runs locally and the badge says Local.</li>
            <li>The email and worklog are written from the stored summary and action items, so they don't send the transcript again.</li>
            <li>Run uses the generators switched on in Prompts: Summary and Action items by default.</li>
            <li>A generator doesn't run again when the same model already ran it on the same transcript; Run again forces it.</li>
          </ul>
        </section>

        <section>
          <h3>Command line</h3>
          <p className="text-muted-foreground">Install it from the source folder with cargo install --path .</p>
          <Snippet text={CLI} />
        </section>

        <section>
          <h3>Configuration</h3>
          <p className="text-muted-foreground">
            Set these in Configuration. An environment variable overrides both; an app opened from Finder doesn't see them.
          </p>
          <dl className="flex flex-col gap-2">
            {ENV.map(([name, value]) => (
              <div key={name}>
                <dt className="font-mono text-[12px] font-medium">{name}</dt>
                <dd className="text-muted-foreground">{value}</dd>
              </div>
            ))}
          </dl>
        </section>
      </div>
    </Pane>
  );
}

function PromptEditor({ setting, onError }: { setting: PromptSetting; onError: (e: string) => void }) {
  const [saved, setSaved] = useState(setting);
  const [draft, setDraft] = useState(setting.prompt);

  async function save(next: Promise<PromptSetting>) {
    try {
      const result = await next;
      setSaved(result);
      setDraft(result.prompt);
    } catch (e) {
      onError(String(e));
    }
  }

  return (
    <div className="mb-8 last:mb-0">
      <div className="mb-1.5 flex items-center gap-3">
        <label className="font-medium" htmlFor={`prompt-${setting.generator}`}>
          {LABELS[setting.generator] ?? setting.generator} system prompt
        </label>
        <span className={saved.is_custom ? "text-[12px] text-primary" : "text-[12px] text-muted-foreground"}>
          {saved.is_custom ? "Custom prompt" : "Built-in prompt"}
        </span>
        <label className="ml-auto flex h-7 cursor-default items-center gap-2 text-[12px] text-muted-foreground">
          {saved.enabled ? "Runs" : "Off"}
          <Switch
            checked={saved.enabled}
            onCheckedChange={(enabled) => prompts.update({ generator: setting.generator, enabled }).then(setSaved, (e) => onError(String(e)))}
            aria-label={`Run ${LABELS[setting.generator] ?? setting.generator}`}
          />
        </label>
      </div>
      <Textarea
        id={`prompt-${setting.generator}`}
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        className="selectable min-h-60 resize-y bg-muted font-mono text-[12px] leading-[1.55]"
      />
      <div className="mt-2 flex items-center justify-end gap-2">
        <Button
          variant="outline"
          size="sm"
          disabled={!saved.is_custom}
          onClick={() => save(prompts.destroy(setting.generator))}
        >
          Reset to built-in
        </Button>
        <Button
          size="sm"
          disabled={draft.trim() === saved.prompt.trim()}
          onClick={() => save(prompts.update({ generator: setting.generator, prompt: draft }))}
        >
          Save prompt
        </Button>
      </div>
    </div>
  );
}

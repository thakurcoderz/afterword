# Afterword

Reads finished Hex meetings (`~/Library/Application Support/hex/meetings/<id>/`) and generates outputs from the transcript: action items now; decisions, follow-up email, story drafts, worklog and detailed summary later. Library + `afterword` CLI; a Tauri menu-bar app comes later.

## Layout

- `src/main.rs` — one line: `console::main()`.
- `src/app.rs` — composition root: `configure()` registers generators; `open_database()` connects through sqlx's Any driver to Postgres or SQLite and runs that backend's migrations; `connect()` uses it and builds the CLI client.
- `src/console/` — clap commands, one file each (`list.rs`, `run.rs`); `dispatch()` is what tests call. `mcp.rs` is a stdio MCP server (hand-rolled JSON-RPC, like Burrow's) whose tools reuse `list`/`run`; tests call `mcp::handle_line`.
- `src/models/meeting.rs` — Hex manifest + `transcript.ndjson` parser (`microphone` = You, `system` = Them). Fails on any `schema_version` other than 1.
- `src/models/setting.rs` — key/value settings (`model`, `prompt.<generator>`), shared with the future settings page.
- `src/models/generator_run.rs` — record (Postgres or SQLite) of each generator's latest output (JSON stored as TEXT: Any has no JSON type) and the transcript sha256 it came from.
- `src/generators/` — `Generator` trait (prompt + JSON schema + render) and one file per generator: `summary` (title, overview, key points, decisions, open questions, chapter sections — one call, to send the transcript once), `actions`, `email` and `worklog`. The last two read the stored summary + action items for the current transcript (`notes_or_transcript`) and only fall back to the transcript. Registered in `app.rs`; order = run order. A plain run takes only the enabled ones (`enabled.<gen>` setting, else `enabled_by_default`: summary and actions on, email and worklog off); `--gen` overrides.
- `src/services/agent_cli.rs` — `ModelClient` over the local agent CLIs: `claude -p`, `codex exec`, `agy --print`, `grok --prompt-file`, picked per call by `Cli::parse(model)` (`haiku` → Claude, `codex` → its default, `agy:<model>`). All are cloud: the transcript goes to the vendor. `models()` asks the CLI for its list; never hard-code model ids. Ollama is the exception: `ollama:<model>` goes to its HTTP API (`/api/chat` with the schema as `format`, via `curl`), runs locally, and has no default model.
- `src/actions/run_generator.rs` — skip-if-unchanged, call model, snap cited `start_ms`, write `<output>/<id>/<gen>.json`, save run.
- `src/config/` — the only code reading env vars / paths. Each `KEYS` entry resolves env var → `config.json` (saved by Settings → Configuration) → `defaults()`; the database defaults to SQLite.
- `src/testing.rs` — `testing::create()` builds the app with `FakeModel`.
- `database/migrations/` (Postgres) and `database/migrations-sqlite/` — sqlx SQL migrations, forward-only. A schema change needs both; keep queries to SQL both accept (`$1` binds, `CURRENT_TIMESTAMP`, `ON CONFLICT`, `RETURNING`).
- `tests/` — feature tests through `console::dispatch`; fixtures under `tests/fixtures/`.

## Menu-bar app (Tauri)

- `src-tauri/` — Tauri 2 crate `afterword-app` (lib `app_lib`), a workspace member that uses the `afterword` library for everything (state = `afterword::App<ClaudeCode>`).
- `src-tauri/src/main.rs` — `afterword-app mcp` runs the CLI's MCP server instead of the app, so Settings → MCP (`handlers/mcp.rs`, which calls `claude mcp add`) can point clients at the installed app.
- `src-tauri/src/app.rs` — composition root: invoke handler, setup (connect + migrate), tray icon, hide-on-close, no Dock icon.
- `src-tauri/src/routes/ipc.rs` — the command list; `src-tauri/src/handlers/<resource>.rs` — `<resource>_<action>` commands.
- `src-tauri/tests/` — IPC feature tests via `testing::create(db, out, fake_claude)`; `tests/fixtures/fake-claude` stands in for the CLI.
- `resources/js/` — React + TypeScript + shadcn/ui: `app.tsx`, `pages/`, `handlers/<resource>.ts` (the only `invoke` callers), `components/`.
- `resources/css/app.css` — theme tokens. Read `theme.md` before building any screen. No Inertia (it needs HTTP).
- Run: `npm run tauri dev`. Tests: `cargo test --workspace`.
- Install: `npm run tauri build && ditto target/release/bundle/macos/Afterword.app /Applications/Afterword.app` (quit the running app first). Finder-launched apps get a minimal PATH, so `config::find_claude` also checks `~/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin`.

## Commands

- `cargo run -- list` / `cargo run -- run <id> [--gen actions] [--model <id>] [--force]`
- `afterword mcp` — MCP server over stdio: `claude mcp add afterword -- afterword mcp`. Tools: `list_meetings`, `meeting_outputs` (stored, no model call), `run_generators` (calls the model).
- `cargo run -- model [<id>]` — show or save the default model (settings table)
- `cargo run -- prompt <gen> [--set <file|-> | --reset]` — show or replace a generator's system prompt
- `cargo test` (needs Burrow Postgres on 127.0.0.1:5432; `.cargo/config.toml` sets `DATABASE_URL` for `sqlx::test`)
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt`

## Env

`AFTERWORD_HEX_DIR`, `AFTERWORD_OUTPUT_DIR`, `AFTERWORD_DATABASE_URL` (default `postgres://postgres@127.0.0.1:5432/afterword`), `AFTERWORD_MODEL` (fallback when no model is saved; default `claude-haiku-5-5`), `AFTERWORD_CLAUDE_BIN` / `_CODEX_BIN` / `_AGY_BIN` / `_GROK_BIN`.

## Rules

- Never write, move or delete anything in Hex's folder.
- One model job at a time, under `nice`. No parallel generations.
- Every generated item carries a `start_ms` that exists in the transcript.
- Tests live in `tests/`, never beside source. Comments explain why, not what.
- No AI attribution in commits or PRs.
- Releases: CI on `main` publishes `v<version>` only when that version has no release yet. A PR that should ship bumps the version (semver) in `src-tauri/tauri.conf.json`, `package.json` and both `Cargo.toml` files.

# Afterword

Afterword reads the meetings that [Hex](https://anoma.ly/hex) ([source on GitHub](https://github.com/anomalyco/hex)) records on your Mac and turns each transcript into the things you'd otherwise write by hand:

- **Summary**: a title (when Hex only has a Meet code), overview, key points, decisions, open questions and topic sections.
- **Action items**: split into *mine* and *theirs*, with owners and due dates when they were said.
- **Follow-up email**: a short recap draft, ready to paste.
- **Worklog**: 3-5 lines for your daily log.

Every point links back to a transcript timestamp, so you can check what the model claims.

It comes as a CLI and a macOS menu-bar app (Tauri + React + shadcn/ui).

## Privacy

- Hex's folder (`~/Library/Application Support/hex/meetings`) is only ever **read**. Nothing there is written, moved or deleted.
- Outputs stay on your Mac: JSON files in `~/Library/Application Support/afterword/<meeting-id>/` and a database: a local SQLite file by default, or the Postgres you configure.
- **Running a generator sends that meeting's transcript to the cloud** through the agent CLI picked in Settings → Model: Claude Code (Anthropic), Codex (OpenAI), Antigravity `agy` (Google) or Grok (xAI). Nothing is sent until you press **Run** or run `afterword run`. The app shows a "Cloud · model" badge wherever a run can happen.
- **Or keep it on your Mac with Ollama**: pick Ollama in Settings → Model and the transcript goes only to the Ollama server on this Mac (`http://127.0.0.1:11434`, changeable in Configuration). The badge then says Local.
- The summary and action items each send the transcript. The email and worklog are written from those stored outputs when they exist, so they don't send it again.

## Requirements

- macOS with [Hex](https://anoma.ly/hex) installed, with its meeting recording used at least once (Afterword was built against Hex 3.6.1, manifest `schema_version` 1)
- At least one model source: an agent CLI, signed in (`claude`, `codex`, `agy` or `grok`, on your PATH or in `~/.local/bin`), or [Ollama](https://ollama.com) with a pulled model (`ollama pull llama3.2`)
- Optional: PostgreSQL, if you'd rather not use the built-in SQLite file (set its URL in Settings → Configuration). Tests need one on `127.0.0.1:5432` with user `postgres`, for example via Burrow.
- Rust (edition 2024) and a recent Node.js (developed on Node 24)

## CLI

```sh
cargo run -- list                                  # meetings, newest first, with what already ran
cargo run -- run <meeting-id>                      # the enabled generators (summary, actions by default)
cargo run -- run <meeting-id> --gen summary,actions
cargo run -- run <meeting-id> --model codex --force   # see Models below
cargo run -- model                                 # show the default model
cargo run -- model sonnet                          # save a new default
cargo run -- prompt actions                        # show a generator's system prompt
cargo run -- prompt actions --set my-prompt.txt    # replace it (--reset to go back)
cargo run -- prompt email --enable                 # include it in plain runs (--disable to leave it out)
```

Email and worklog are off by default: switch them on in Settings → Prompts or with `prompt <gen> --enable`, or name them with `--gen`.

Models: `claude`, `codex`, `agy` or `grok` alone use that CLI with its own default model; `ollama:<model>` (`ollama:llama3.2:3b`) runs a pulled model locally; `<cli>:<model>` picks one (`codex:gpt-6-luna`, `agy:gemini-4-hydrogen-high`); `haiku`, `sonnet`, `opus` or a full Claude id go through Claude Code. Settings → Model asks each installed CLI for its current models (`codex debug models`, `agy models`, `grok models`, Ollama's `/api/tags`), so new ones appear without an update.

A generator doesn't run again when the same model already ran it on the same transcript; use `--force` to redo it.

## Menu-bar app

```sh
npm install
npm run tauri dev
```

The app lives in the menu bar (no Dock icon). It has a meeting list with **⌘K** search over titles and transcripts, filters by source and run state, tabs for each output with copy buttons, and Settings to pick the model and edit every prompt.

To build and install:

```sh
npm run tauri build
ditto target/release/bundle/macos/Afterword.app /Applications/Afterword.app
```

Quit the running app from its menu-bar icon before replacing it.

## AI agents (MCP)

`afterword mcp` is a [Model Context Protocol](https://modelcontextprotocol.io) server over stdio. The easiest way to set it up is the app's **Settings → MCP**: one button adds it to Claude Code, and it shows copyable config for the other clients. The app's own binary (`/Applications/Afterword.app/Contents/MacOS/afterword-app mcp`) serves it, so no separate install is needed.

Without the app, install the CLI; AI clients start it themselves:

```sh
cargo install --path .     # puts afterword in ~/.cargo/bin
```

Tools:

- `list_meetings`: meetings, newest first, with what already ran
- `meeting_outputs`: the stored summary, action items, email and worklog as Markdown (never calls the model)
- `run_generators`: generates outputs for a meeting. This sends its transcript to the configured Claude model and can take minutes.

**Claude Code**

```sh
claude mcp add afterword -- afterword mcp
```

**Claude Desktop**: `~/Library/Application Support/Claude/claude_desktop_config.json`

```json
{
  "mcpServers": {
    "afterword": {
      "command": "/Users/<you>/.cargo/bin/afterword",
      "args": ["mcp"]
    }
  }
}
```

**Cursor**: `~/.cursor/mcp.json` (or `.cursor/mcp.json` in a project) takes the same `mcpServers` block as Claude Desktop.

**VS Code**: `.vscode/mcp.json`

```json
{
  "servers": {
    "afterword": {
      "command": "/Users/<you>/.cargo/bin/afterword",
      "args": ["mcp"]
    }
  }
}
```

**Zed**: `settings.json`

```json
{
  "context_servers": {
    "afterword": {
      "command": { "path": "/Users/<you>/.cargo/bin/afterword", "args": ["mcp"] }
    }
  }
}
```

Apps opened from Finder get a minimal PATH, so the JSON configs use the binary's full path (`which afterword`). If you configured Postgres, it must be running. Check the server with the MCP Inspector: `npx @modelcontextprotocol/inspector afterword mcp`.

## Configuration

Model and prompts are set in the app's Settings or with `afterword model` / `afterword prompt`.

**Settings → Configuration** sets the database, the Hex and output folders (with a folder picker) and each CLI's path. Each value is checked before it's saved to `~/Library/Application Support/afterword/config.json` (readable only by you, since a database URL can hold a password) and applies after a restart. Reset goes back to the default. Switching databases copies nothing: the new one starts empty.

An environment variable beats both the saved value and the default (an app opened from Finder doesn't see them):

| Variable | Default |
|---|---|
| `AFTERWORD_DATABASE_URL` | `sqlite://~/Library/Application Support/afterword/afterword.db` (a `postgres://` URL also works) |
| `AFTERWORD_HEX_DIR` | `~/Library/Application Support/hex/meetings` |
| `AFTERWORD_OUTPUT_DIR` | `~/Library/Application Support/afterword` |
| `AFTERWORD_MODEL` | `claude-haiku-5-5` (used until a model is saved in Settings) |
| `AFTERWORD_CLAUDE_BIN`, `AFTERWORD_CODEX_BIN`, `AFTERWORD_AGY_BIN`, `AFTERWORD_GROK_BIN` | that CLI on PATH, then `~/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin` |
| `AFTERWORD_OLLAMA_URL` | `http://127.0.0.1:11434` |

## Development

```sh
cargo test --workspace                          # needs Postgres; tests create throwaway databases
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

Tests use fixture meetings and a fake model, so they never call Claude. Code layout and conventions are in [AGENTS.md](AGENTS.md); the visual system is in [theme.md](theme.md).

Every push runs the tests on macOS, on any branch, which covers every pull request. On `main`, once the tests pass, a version that has no release yet is built and published as `v<version>` in [releases](https://github.com/thakurcoderz/afterword/releases), with an unsigned Apple Silicon `.dmg`. To ship, bump the version in `src-tauri/tauri.conf.json`, `package.json` and both `Cargo.toml` files in the pull request; merges that keep the version only run the tests. After installing, run `xattr -dr com.apple.quarantine /Applications/Afterword.app` once so macOS will open it.

## License

[MIT](LICENSE)

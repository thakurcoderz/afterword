use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use super::ModelClient;
use crate::config::Config;
use crate::support::{Error, Result};

/// What a run can go through. The agent CLIs send the transcript to their vendor's cloud; Ollama runs the model on
/// this Mac (or wherever `ollama_url` points).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cli {
    Claude,
    Codex,
    Agy,
    Grok,
    Ollama,
}

impl Cli {
    pub const ALL: [Cli; 5] = [Cli::Claude, Cli::Codex, Cli::Agy, Cli::Grok, Cli::Ollama];

    pub fn id(self) -> &'static str {
        match self {
            Cli::Claude => "claude",
            Cli::Codex => "codex",
            Cli::Agy => "agy",
            Cli::Grok => "grok",
            Cli::Ollama => "ollama",
        }
    }

    /// Splits a model setting: `claude-haiku-5-5` is Claude, `codex` is Codex with its own default model,
    /// `agy:gemini-4-hydrogen-high` is that model through agy. Plain ids stay Claude so older settings and runs still mean the same.
    pub fn parse(engine: &str) -> (Cli, Option<&str>) {
        let named = |id: &str| Cli::ALL.into_iter().find(|cli| cli.id() == id);
        match engine.split_once(':') {
            Some((cli, model)) if let Some(cli) = named(cli) => (cli, Some(model)),
            _ => match named(engine) {
                Some(cli) => (cli, None),
                None => (Cli::Claude, Some(engine)),
            },
        }
    }
}

/// Runs a model through one of the local agent CLIs, picked per call from the model setting.
pub struct AgentCli {
    bins: [(Cli, String); 5],
    ollama_url: String,
    scratch_dir: PathBuf,
}

impl AgentCli {
    pub fn new(config: &Config) -> Self {
        Self {
            bins: [
                (Cli::Claude, config.claude_bin.clone()),
                (Cli::Codex, config.codex_bin.clone()),
                (Cli::Agy, config.agy_bin.clone()),
                (Cli::Grok, config.grok_bin.clone()),
                // Ollama is an HTTP API; macOS's curl talks to it, so no HTTP client is compiled in.
                (Cli::Ollama, "curl".into()),
            ],
            ollama_url: config.ollama_url.trim_end_matches('/').to_owned(),
            scratch_dir: config.scratch_dir.clone(),
        }
    }

    /// What can be picked for `cli`, as model settings: its own default (the bare id) first, then what the CLI lists now,
    /// so new models show up without a release.
    pub async fn models(&self, cli: Cli) -> Result<Vec<String>> {
        let listed = match cli {
            // claude can't list models; its aliases always point at the newest of each tier.
            Cli::Claude => vec!["haiku".into(), "sonnet".into(), "opus".into()],
            Cli::Codex => self.list(cli, &["debug", "models"]).await?,
            Cli::Agy | Cli::Grok => self.list(cli, &["models"]).await?,
            // Ollama has no default model: only what has been pulled can run.
            Cli::Ollama => {
                let tags = format!("{}/api/tags", self.ollama_url);
                let models = self.list(cli, &["-sS", &tags]).await?;
                return Ok(models.into_iter().map(|m| format!("ollama:{m}")).collect());
            }
        };
        let prefix = |model: String| match cli {
            Cli::Claude => model,
            _ => format!("{}:{model}", cli.id()),
        };
        Ok(std::iter::once(cli.id().to_owned())
            .chain(listed.into_iter().map(prefix))
            .collect())
    }

    async fn list(&self, cli: Cli, args: &[&str]) -> Result<Vec<String>> {
        let bin = self.bin(cli);
        let run = Command::new(bin)
            .args(args)
            .current_dir(&self.scratch_dir)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output();
        let output = tokio::time::timeout(std::time::Duration::from_secs(30), run)
            .await
            .map_err(|_| Error::Model(format!("{bin} took too long to list models")))?
            .map_err(|e| Error::Model(format!("could not start {bin}: {e}")))?;
        if !output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Model(format!(
                "{}could not list models: {}{}",
                self.unreachable_hint(cli),
                stderr.trim(),
                stdout.trim()
            )));
        }
        Ok(parse_models(cli, &String::from_utf8_lossy(&output.stdout)))
    }

    fn unreachable_hint(&self, cli: Cli) -> String {
        match cli {
            Cli::Ollama => format!(
                "Ollama isn't answering at {} (open the Ollama app or run `ollama serve`). ",
                self.ollama_url
            ),
            _ => String::new(),
        }
    }

    fn bin(&self, cli: Cli) -> &str {
        &self
            .bins
            .iter()
            .find(|(c, _)| *c == cli)
            .expect("every cli has a bin")
            .1
    }
}

impl ModelClient for AgentCli {
    async fn complete(&self, engine: &str, system: &str, user: &str, schema: &Value) -> Result<Value> {
        let (cli, model) = Cli::parse(engine);
        let bin = self.bin(cli);
        let schema_text = schema.to_string();
        // Codex reads its schema and grok its prompt from files; both are removed when the call ends.
        let scratch = Scratch::new(&self.scratch_dir);

        // No tools, MCP servers, memory or project config: the model should only read the transcript and answer.
        let mut args: Vec<String> = Vec::new();
        let mut stdin = String::new();
        match cli {
            Cli::Claude => {
                args.extend(["-p", "--output-format", "json", "--json-schema", &schema_text].map(String::from));
                args.extend(["--system-prompt", system, "--tools", "", "--strict-mcp-config"].map(String::from));
                args.extend(["--no-session-persistence", "--setting-sources", ""].map(String::from));
                args.extend(model.map(|m| format!("--model={m}")));
                stdin.push_str(user);
            }
            Cli::Codex => {
                let schema_file = scratch.write("schema.json", &schema_text)?;
                args.extend(
                    ["exec", "--skip-git-repo-check", "--ephemeral", "--sandbox", "read-only"].map(String::from),
                );
                args.extend(["--ignore-user-config", "--ignore-rules", "--color", "never"].map(String::from));
                args.push(format!("--output-schema={}", schema_file.display()));
                args.extend(model.map(|m| format!("--model={m}")));
                args.push("-".into());
                // Codex has no system-prompt flag, so the instructions lead the prompt.
                stdin = format!("{system}\n\n{user}");
            }
            Cli::Agy => {
                args.extend(["--output-format", "json", "--json-schema", &schema_text].map(String::from));
                args.extend(["--mode", "plan", "--disable-slash-commands"].map(String::from));
                args.extend(model.map(|m| format!("--model={m}")));
                // agy's print mode only takes the prompt as an argument; macOS allows ~1 MiB, far above a transcript.
                args.push(format!("--print={system}\n\n{user}"));
            }
            Cli::Grok => {
                let prompt_file = scratch.write("prompt.txt", user)?;
                args.push(format!("--prompt-file={}", prompt_file.display()));
                args.extend(["--output-format", "json", "--json-schema", &schema_text].map(String::from));
                args.extend(["--system-prompt-override", system, "--tools", ""].map(String::from));
                args.extend(["--no-memory", "--no-subagents", "--disable-web-search"].map(String::from));
                args.extend(model.map(|m| format!("--model={m}")));
            }
            Cli::Ollama => {
                let model = model.ok_or_else(|| {
                    Error::Model("pick an Ollama model (ollama:<model>); `ollama list` shows what's pulled".into())
                })?;
                args.extend(["-sS", "-X", "POST", "-H", "Content-Type: application/json"].map(String::from));
                args.extend([
                    "--data-binary".into(),
                    "@-".into(),
                    format!("{}/api/chat", self.ollama_url),
                ]);
                stdin = ollama_request(model, system, user, schema).to_string();
            }
        }

        let mut child = Command::new("nice")
            .args(["-n", "10", bin])
            .args(&args)
            // A neutral cwd keeps a project's CLAUDE.md / AGENTS.md out of the prompt.
            .current_dir(&self.scratch_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| Error::Model(format!("could not start {bin}: {e}")))?;

        // Write stdin while reading stdout so a long transcript can't fill a pipe and deadlock.
        let mut pipe = child.stdin.take().expect("stdin is piped");
        let writer = tokio::spawn(async move { pipe.write_all(stdin.as_bytes()).await });

        let output = child
            .wait_with_output()
            .await
            .map_err(|e| Error::Model(e.to_string()))?;
        writer
            .await
            .map_err(|e| Error::Model(e.to_string()))?
            .map_err(|e| Error::Model(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            return Err(Error::Model(format!(
                "{}{bin} exited {}: {}{}",
                self.unreachable_hint(cli),
                output.status,
                stderr.trim(),
                stdout.trim()
            )));
        }
        parse_reply(cli, &output.stdout)
    }
}

/// The structured answer out of each CLI's stdout.
pub fn parse_reply(cli: Cli, stdout: &[u8]) -> Result<Value> {
    let reply: Value = serde_json::from_slice(stdout)?;
    let failed = |message: Option<&str>| Err(Error::Model(message.unwrap_or("unknown error").into()));
    match cli {
        // Codex prints only the final message, which the schema makes the answer itself.
        Cli::Codex => return Ok(reply),
        // `/api/chat` answers with the message text, which `format` makes JSON matching the schema.
        Cli::Ollama => {
            if let Some(error) = reply["error"].as_str() {
                return failed(Some(error));
            }
            let content = reply["message"]["content"]
                .as_str()
                .ok_or_else(|| Error::Model("ollama reply had no message".into()))?;
            return Ok(serde_json::from_str(content)?);
        }
        Cli::Claude if reply["is_error"].as_bool() == Some(true) => return failed(reply["result"].as_str()),
        Cli::Agy if reply["status"].as_str() != Some("SUCCESS") => return failed(reply["error"].as_str()),
        Cli::Grok if reply["type"].as_str() == Some("error") => return failed(reply["message"].as_str()),
        _ => {}
    }
    reply
        .get("structured_output")
        .cloned()
        .ok_or_else(|| Error::Model(format!("{} reply had no structured_output", cli.id())))
}

/// Model ids out of a CLI's model listing.
pub fn parse_models(cli: Cli, stdout: &str) -> Vec<String> {
    match cli {
        Cli::Claude => Vec::new(),
        // A JSON catalog; models hidden from Codex's own picker are internal.
        Cli::Codex => serde_json::from_str::<Value>(stdout)
            .ok()
            .and_then(|catalog| catalog["models"].as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter(|m| m["visibility"].as_str() == Some("list"))
            .filter_map(|m| m["slug"].as_str().map(str::to_owned))
            .collect(),
        // `<id>\t<display name>` per line.
        Cli::Agy => stdout
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(id, _)| id.trim().to_owned())
            .collect(),
        // `/api/tags`: the pulled models, by name (`llama3.2:3b`).
        Cli::Ollama => serde_json::from_str::<Value>(stdout)
            .ok()
            .and_then(|tags| tags["models"].as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|m| m["name"].as_str().map(str::to_owned))
            .collect(),
        // "Available models:" then `  * <id> (default)` / `    <id>` lines; "default" is the bare id already.
        Cli::Grok => stdout
            .lines()
            .skip_while(|line| !line.starts_with("Available models"))
            .skip(1)
            .filter_map(|line| line.trim().trim_start_matches("* ").split_whitespace().next())
            .filter(|id| *id != "default")
            .map(str::to_owned)
            .collect(),
    }
}

/// The `/api/chat` body: the schema goes in `format` (structured outputs), temperature 0 for repeatable notes.
pub fn ollama_request(model: &str, system: &str, user: &str, schema: &Value) -> Value {
    // Ollama's default context is a few thousand tokens and silently drops the rest of a long transcript, so ask for
    // enough. shortcut: ~3 characters per token plus room for the answer; count with the model's tokenizer if it still truncates.
    let needed = (system.len() + user.len()) / 3 + 4096;
    let num_ctx = (needed.div_ceil(1024) * 1024).max(8192);
    serde_json::json!({
        "model": model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
        "format": schema,
        "stream": false,
        "options": { "temperature": 0, "num_ctx": num_ctx },
    })
}

/// Per-call files under the scratch dir, deleted on drop.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(root: &Path) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        Self {
            dir: root.join(format!("afterword-{}-{nanos}", std::process::id())),
        }
    }

    fn write(&self, name: &str, text: &str) -> Result<PathBuf> {
        std::fs::create_dir_all(&self.dir).map_err(Error::io(&self.dir))?;
        let path = self.dir.join(name);
        std::fs::write(&path, text).map_err(Error::io(&path))?;
        Ok(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

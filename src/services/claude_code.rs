use std::path::PathBuf;
use std::process::Stdio;

use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use super::ModelClient;
use crate::config::Config;
use crate::support::{Error, Result};

/// The local `claude` CLI. It sends the transcript to Anthropic's API, so it is a cloud model.
pub struct ClaudeCode {
    bin: String,
    scratch_dir: PathBuf,
}

impl ClaudeCode {
    pub fn new(config: &Config) -> Self {
        Self {
            bin: config.claude_bin.clone(),
            scratch_dir: config.scratch_dir.clone(),
        }
    }
}

impl ModelClient for ClaudeCode {
    async fn complete(&self, model: &str, system: &str, user: &str, schema: &Value) -> Result<Value> {
        // No tools, MCP servers, settings or hooks: the model should only read the transcript and answer.
        let mut child = Command::new("nice")
            .args(["-n", "10", &self.bin, "-p", "--model", model, "--output-format", "json"])
            .args(["--json-schema", &schema.to_string(), "--system-prompt", system])
            .args([
                "--tools",
                "",
                "--strict-mcp-config",
                "--no-session-persistence",
                "--setting-sources",
                "",
            ])
            // A neutral cwd keeps a project's CLAUDE.md out of the prompt.
            .current_dir(&self.scratch_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| Error::Model(format!("could not start {}: {e}", self.bin)))?;

        // Write stdin while reading stdout so a long transcript can't fill a pipe and deadlock.
        let mut stdin = child.stdin.take().expect("stdin is piped");
        let user = user.to_owned();
        let writer = tokio::spawn(async move { stdin.write_all(user.as_bytes()).await });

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
                "{} exited {}: {}{}",
                self.bin,
                output.status,
                stderr.trim(),
                stdout.trim()
            )));
        }

        let reply: Value = serde_json::from_slice(&output.stdout)?;
        if reply["is_error"].as_bool() == Some(true) {
            return Err(Error::Model(reply["result"].as_str().unwrap_or("unknown error").into()));
        }
        reply
            .get("structured_output")
            .cloned()
            .ok_or_else(|| Error::Model("reply had no structured_output".into()))
    }
}

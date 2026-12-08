use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Serialize;
use serde_json::Value;
use tauri::State;

use crate::AppState;
use crate::support::{Error, Result};

#[derive(Serialize)]
pub struct McpSetup {
    /// The executable an MCP client should start with the `mcp` argument: this app's own binary.
    pub command: String,
    /// The command Claude Code has registered for `afterword` at user scope, if any.
    pub claude_code: Option<String>,
}

#[tauri::command]
pub async fn mcp_show() -> Result<McpSetup> {
    let command = std::env::current_exe().map_err(Error::Io)?.display().to_string();
    Ok(McpSetup {
        command,
        claude_code: claude_code_command(),
    })
}

/// Adds (or re-points) the `afterword` server in Claude Code's user config through its own CLI.
#[tauri::command]
pub async fn mcp_store(state: State<'_, AppState>) -> Result<McpSetup> {
    let claude = state.config.claude_bin.clone();
    let command = mcp_show().await?.command;
    tauri::async_runtime::spawn_blocking(move || {
        // `mcp add` refuses an existing name, so drop our own old entry first; failing means there was none.
        let _ = claude_mcp(&claude, &["remove", "-s", "user", "afterword"]);
        claude_mcp(&claude, &["add", "-s", "user", "afterword", "--", &command, "mcp"])
    })
    .await??;
    mcp_show().await
}

fn claude_mcp(claude: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(claude)
        .arg("mcp")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(Error::Io)?;
    if output.status.success() {
        return Ok(());
    }
    Err(Error::Claude(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// Claude Code keeps user-scope servers in `~/.claude.json` under `mcpServers`.
fn claude_code_command() -> Option<String> {
    let path = PathBuf::from(std::env::var_os("HOME")?).join(".claude.json");
    let config: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    config["mcpServers"]["afterword"]["command"].as_str().map(str::to_owned)
}

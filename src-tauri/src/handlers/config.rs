use afterword::config::{self, KEYS, load_saved};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime, State};

use crate::AppState;
use crate::support::{Error, Result};

#[derive(Serialize)]
pub struct ConfigEntry {
    pub key: &'static str,
    /// The value this run of the app uses (a database password is hidden).
    pub value: String,
    pub default: String,
    /// "env" (an AFTERWORD_* variable, which Settings can't override), "saved" or "default".
    pub source: &'static str,
    /// What the next start will use, when a saved change waits for a restart.
    pub pending: Option<String>,
}

#[derive(Deserialize)]
pub struct ConfigInput {
    pub key: String,
    /// Empty goes back to the default.
    pub value: String,
}

#[tauri::command]
pub async fn config_show(state: State<'_, AppState>) -> Result<Vec<ConfigEntry>> {
    let c = &state.config;
    let saved = load_saved(&c.config_file)?;
    let defaults = config::defaults(&config::home()?);
    let in_use = |key: &str| match key {
        "database_url" => c.database_url.clone(),
        "hex_dir" => c.hex_dir.display().to_string(),
        "output_dir" => c.output_dir.display().to_string(),
        "claude_bin" => c.claude_bin.clone(),
        "codex_bin" => c.codex_bin.clone(),
        "agy_bin" => c.agy_bin.clone(),
        "grok_bin" => c.grok_bin.clone(),
        "ollama_url" => c.ollama_url.clone(),
        _ => unreachable!("every key is listed"),
    };

    Ok(KEYS
        .iter()
        .map(|&(key, var)| {
            let value = in_use(key);
            let next = saved.get(key).cloned().unwrap_or_else(|| defaults[key].clone());
            let source = if std::env::var_os(var).is_some() {
                "env"
            } else if saved.contains_key(key) {
                "saved"
            } else {
                "default"
            };
            ConfigEntry {
                key,
                pending: (source != "env" && next != value).then(|| hide_password(&next)),
                value: hide_password(&value),
                default: defaults[key].clone(),
                source,
            }
        })
        .collect())
}

/// Checks the value before saving it, so a bad one never stops the app from starting. Takes effect on restart;
/// switching databases copies nothing.
#[tauri::command]
pub async fn config_update(state: State<'_, AppState>, input: ConfigInput) -> Result<Vec<ConfigEntry>> {
    let value = input.value.trim();
    if !value.is_empty() {
        check(&input.key, value).await?;
    }
    config::save(
        &state.config.config_file,
        &input.key,
        Some(value).filter(|v| !v.is_empty()),
    )?;
    config_show(state).await
}

async fn check(key: &str, value: &str) -> Result<()> {
    let path = std::path::Path::new(value);
    match key {
        "database_url" => afterword::open_database(value).await?.close().await,
        "hex_dir" if !path.is_dir() => return Err(Error::Invalid(format!("{value} is not a folder"))),
        "output_dir" => std::fs::create_dir_all(path).map_err(Error::Io)?,
        "ollama_url" if !value.starts_with("http://") && !value.starts_with("https://") => {
            return Err(Error::Invalid(format!("{value} is not an http:// or https:// URL")));
        }
        k if k.ends_with("_bin") && !path.is_file() => {
            return Err(Error::Invalid(format!("{value} is not a file")));
        }
        _ => {}
    }
    Ok(())
}

#[tauri::command]
pub fn app_restart<R: Runtime>(app: AppHandle<R>) {
    app.restart();
}

/// `postgres://me:secret@host/db` → `postgres://me:•••@host/db`.
pub fn hide_password(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    match rest.split_once('@') {
        Some((user_info, host)) if user_info.contains(':') => {
            let user = user_info.split(':').next().unwrap_or_default();
            format!("{scheme}://{user}:•••@{host}")
        }
        _ => url.to_owned(),
    }
}

use afterword::models::PromptSetting;
use serde::{Deserialize, Serialize};
use tauri::State;

use afterword::config::Config;

use crate::AppState;
use crate::support::Result;

#[derive(Serialize)]
pub struct Settings {
    pub model: String,
    pub prompts: Vec<PromptSetting>,
    /// Agent CLIs found on this Mac, by id (claude, codex, agy, grok).
    pub installed_clis: Vec<&'static str>,
}

#[derive(Deserialize)]
pub struct SettingsInput {
    pub model: String,
}

#[tauri::command]
pub async fn settings_show(state: State<'_, AppState>) -> Result<Settings> {
    Ok(Settings {
        model: state.model(None).await?,
        prompts: state.prompt_settings().await?,
        installed_clis: installed_clis(&state.config),
    })
}

#[tauri::command]
pub async fn settings_update(state: State<'_, AppState>, input: SettingsInput) -> Result<Settings> {
    state.save_model(&input.model).await?;
    settings_show(state).await
}

fn installed_clis(config: &Config) -> Vec<&'static str> {
    [
        ("claude", &config.claude_bin),
        ("codex", &config.codex_bin),
        ("agy", &config.agy_bin),
        ("grok", &config.grok_bin),
    ]
    .into_iter()
    .filter(|(_, bin)| std::path::Path::new(bin).is_file())
    .map(|(id, _)| id)
    // Ollama is used over HTTP, so the app counts as installed even if its CLI isn't on PATH.
    .chain(ollama_installed().then_some("ollama"))
    .collect()
}

fn ollama_installed() -> bool {
    let cli = afterword::config::home().map(|home| afterword::config::find_cli(&home, "ollama"));
    cli.is_ok_and(|bin| std::path::Path::new(&bin).is_file())
        || std::path::Path::new("/Applications/Ollama.app").is_dir()
}

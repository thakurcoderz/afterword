use afterword::models::{PromptSetting, Setting};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::AppState;
use crate::support::Result;

#[derive(Serialize)]
pub struct Settings {
    pub model: String,
    pub models: Vec<&'static str>,
    pub prompts: Vec<PromptSetting>,
}

#[derive(Deserialize)]
pub struct SettingsInput {
    pub model: String,
}

#[tauri::command]
pub async fn settings_show(state: State<'_, AppState>) -> Result<Settings> {
    Ok(Settings {
        model: state.model(None).await?,
        models: Setting::KNOWN_MODELS.to_vec(),
        prompts: state.prompt_settings().await?,
    })
}

#[tauri::command]
pub async fn settings_update(state: State<'_, AppState>, input: SettingsInput) -> Result<Settings> {
    state.save_model(&input.model).await?;
    settings_show(state).await
}

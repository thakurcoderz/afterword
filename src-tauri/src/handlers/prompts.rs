use afterword::models::PromptSetting;
use serde::Deserialize;
use tauri::State;

use crate::AppState;
use crate::support::Result;

#[derive(Deserialize)]
pub struct PromptInput {
    pub generator: String,
    pub prompt: Option<String>,
    pub enabled: Option<bool>,
}

/// Saves a custom prompt, switches the generator on or off for plain runs, or both.
#[tauri::command]
pub async fn prompts_update(state: State<'_, AppState>, input: PromptInput) -> Result<PromptSetting> {
    if let Some(enabled) = input.enabled {
        state.save_enabled(&input.generator, enabled).await?;
    }
    if let Some(prompt) = &input.prompt {
        return Ok(state.save_prompt(&input.generator, Some(prompt)).await?);
    }
    Ok(state.prompt_setting_for(&input.generator).await?)
}

/// Removes the custom prompt, so the generator goes back to its built-in one.
#[tauri::command]
pub async fn prompts_destroy(state: State<'_, AppState>, generator: String) -> Result<PromptSetting> {
    Ok(state.save_prompt(&generator, None).await?)
}

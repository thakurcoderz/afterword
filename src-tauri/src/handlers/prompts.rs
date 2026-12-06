use afterword::models::PromptSetting;
use serde::Deserialize;
use tauri::State;

use crate::AppState;
use crate::support::Result;

#[derive(Deserialize)]
pub struct PromptInput {
    pub generator: String,
    pub prompt: String,
}

#[tauri::command]
pub async fn prompts_update(state: State<'_, AppState>, input: PromptInput) -> Result<PromptSetting> {
    Ok(state.save_prompt(&input.generator, Some(&input.prompt)).await?)
}

/// Removes the custom prompt, so the generator goes back to its built-in one.
#[tauri::command]
pub async fn prompts_destroy(state: State<'_, AppState>, generator: String) -> Result<PromptSetting> {
    Ok(state.save_prompt(&generator, None).await?)
}

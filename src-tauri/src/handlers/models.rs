use afterword::services::Cli;
use tauri::State;

use crate::AppState;
use crate::support::{Error, Result};

/// The model settings `cli` offers right now: its own default first, then what the CLI itself lists.
#[tauri::command]
pub async fn models_index(state: State<'_, AppState>, cli: String) -> Result<Vec<String>> {
    let cli = Cli::ALL
        .into_iter()
        .find(|c| c.id() == cli)
        .ok_or_else(|| Error::UnknownCli(cli))?;
    Ok(state.model.models(cli).await?)
}

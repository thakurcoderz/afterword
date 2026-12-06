use afterword::models::{Meeting, TranscriptHit};
use tauri::State;

use crate::AppState;
use crate::support::Result;

const LIMIT: usize = 40;

/// Transcript lines matching `query`; meeting titles are filtered in the frontend, which already has them.
#[tauri::command]
pub async fn searches_index(state: State<'_, AppState>, query: String) -> Result<Vec<TranscriptHit>> {
    let hex_dir = state.config.hex_dir.clone();
    // Reads ~200 files; keep it off the async workers.
    let hits = tauri::async_runtime::spawn_blocking(move || Meeting::search(&hex_dir, &query, LIMIT)).await?;
    Ok(hits?)
}

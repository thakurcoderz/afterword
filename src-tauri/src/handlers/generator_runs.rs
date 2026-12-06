use afterword::actions::{RunResult, run_meeting};
use tauri::State;

use crate::AppState;
use crate::support::Result;

/// Runs every generator on a meeting with the saved model. This sends the transcript to that model.
#[tauri::command]
pub async fn generator_runs_store(state: State<'_, AppState>, id: String, force: bool) -> Result<Vec<RunResult>> {
    let (_, results) = run_meeting(state.inner(), &id, &[], None, force).await?;
    Ok(results)
}

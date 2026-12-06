use afterword::generators::summary;
use afterword::models::{GeneratorRun, Meeting};
use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::support::Result;

#[derive(Serialize)]
pub struct MeetingRow {
    #[serde(flatten)]
    pub meeting: Meeting,
    /// Ids of the generators that already have output for this meeting.
    pub generators: Vec<String>,
    /// Hex's title, or the summary's when Hex only had a Meet code.
    pub display_title: String,
}

#[derive(Serialize)]
pub struct MeetingDetail {
    pub meeting: Meeting,
    pub display_title: String,
    pub runs: Vec<GeneratorRun>,
}

#[tauri::command]
pub async fn meetings_index(state: State<'_, AppState>) -> Result<Vec<MeetingRow>> {
    let meetings = Meeting::all(&state.config.hex_dir)?;
    let runs = GeneratorRun::all(&state.db).await?;

    Ok(meetings
        .into_iter()
        .map(|meeting| {
            let runs: Vec<&GeneratorRun> = runs.iter().filter(|run| run.meeting_id == meeting.id).collect();
            let generators = runs.iter().map(|run| run.generator.clone()).collect();
            let display_title = display_title(&meeting, &runs);
            MeetingRow {
                meeting,
                generators,
                display_title,
            }
        })
        .collect())
}

#[tauri::command]
pub async fn meetings_show(state: State<'_, AppState>, id: String) -> Result<MeetingDetail> {
    let meeting = Meeting::find(&state.config.hex_dir, &id)?;
    let runs = GeneratorRun::for_meeting(&state.db, &meeting.id).await?;

    let display_title = display_title(&meeting, &runs.iter().collect::<Vec<_>>());
    Ok(MeetingDetail {
        meeting,
        display_title,
        runs,
    })
}

fn display_title(meeting: &Meeting, runs: &[&GeneratorRun]) -> String {
    let generated = runs.iter().find_map(|run| summary::title(&run.output));
    meeting.display_title(generated).to_owned()
}

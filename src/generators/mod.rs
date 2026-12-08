mod action_items;
mod follow_up_email;
pub mod summary;
mod worklog;

pub use action_items::ActionItems;
pub use follow_up_email::FollowUpEmail;
pub use summary::Summary;
pub use worklog::Worklog;

use std::collections::BTreeMap;

use serde_json::Value;

use crate::models::{Meeting, Transcript};

/// Outputs already generated for the meeting's current transcript, by generator id.
pub type Outputs = BTreeMap<String, Value>;

/// A prompt plus the JSON schema its answer must match. Items in the answer carry a `start_ms`.
pub trait Generator: Send + Sync {
    /// Used for `--gen`, the output file name and the stored run.
    fn id(&self) -> &'static str;
    fn system_prompt(&self) -> &'static str;
    fn schema(&self) -> Value;
    fn render(&self, output: &Value) -> String;

    /// Whether a plain run includes this generator until the user switches it on or off.
    fn enabled_by_default(&self) -> bool {
        true
    }

    fn prompt(&self, meeting: &Meeting, transcript: &Transcript, _earlier: &Outputs) -> String {
        format!(
            "Meeting: {}\nSource: {}\n\nTranscript:\n{}",
            meeting.title,
            meeting.app.as_deref().unwrap_or("unknown"),
            transcript.to_prompt_text()
        )
    }
}

/// What derived generators work from: the summary and action items when they exist for this transcript
/// (a fraction of the tokens), otherwise the transcript itself.
fn notes_or_transcript(meeting: &Meeting, transcript: &Transcript, earlier: &Outputs) -> String {
    let header = format!(
        "Meeting: {}\nSource: {}\n\n",
        meeting.short_title(),
        meeting.app.as_deref().unwrap_or("unknown")
    );

    let Some(summary) = earlier.get("summary") else {
        return format!("{header}Transcript:\n{}", transcript.to_prompt_text());
    };
    let actions = earlier
        .get("actions")
        .map(|a| format!("\nAction items:\n{a}\n"))
        .unwrap_or_default();
    format!("{header}Summary:\n{summary}\n{actions}")
}

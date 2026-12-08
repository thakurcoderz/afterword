use serde_json::{Value, json};

use super::{Generator, Outputs, notes_or_transcript};
use crate::models::{Meeting, Transcript, clock};

/// A few lines for the daily log; each line links back to where it happened.
pub struct Worklog;

impl Generator for Worklog {
    fn id(&self) -> &'static str {
        "worklog"
    }

    fn enabled_by_default(&self) -> bool {
        false
    }

    fn system_prompt(&self) -> &'static str {
        "You write a daily worklog entry for the person who recorded a meeting (\"You\"): a note they will read \
later to remember what happened and what they did.

You get either the meeting's summary and action items as JSON, or its raw transcript. A transcript comes from \
speech recognition and may contain misheard words and mixed Hindi/English; read through the errors for the \
intent.

Return 3-5 `entries`, most important first. Each entry is one short line in past tense without a subject \
(\"Reviewed the deploy pipeline with Priya; agreed it should wait for migrations.\"), naming people and \
systems when known, and ending with what You owe next if anything. Each entry has the `start_ms` where it \
happened: copy it from the summary point or action item it comes from, or use the @start_ms of the transcript \
line. Never invent work that wasn't discussed."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "entries": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": { "text": { "type": "string" }, "start_ms": { "type": "integer" } },
                        "required": ["text", "start_ms"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["entries"],
            "additionalProperties": false
        })
    }

    fn prompt(&self, meeting: &Meeting, transcript: &Transcript, earlier: &Outputs) -> String {
        notes_or_transcript(meeting, transcript, earlier)
    }

    fn render(&self, output: &Value) -> String {
        output["entries"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|e| {
                format!(
                    "- [{}] {}\n",
                    clock(e["start_ms"].as_i64().unwrap_or_default()),
                    e["text"].as_str().unwrap_or_default()
                )
            })
            .collect()
    }
}

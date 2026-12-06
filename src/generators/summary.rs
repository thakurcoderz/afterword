use serde_json::{Value, json};

use super::{Generator, Outputs};
use crate::models::{Meeting, Transcript, clock};

/// A detailed summary plus a real title, since Hex's titles are often just the recording window's name.
pub struct Summary;

impl Generator for Summary {
    fn id(&self) -> &'static str {
        "summary"
    }

    fn system_prompt(&self) -> &'static str {
        "You summarize a meeting transcript for the person who recorded it.

Each line is `[mm:ss @start_ms] Speaker: text`. `You` is the person who recorded the meeting; `Them` is everyone \
else on the call, not separated by person. Some lines start with a real name (`Priya: ...`).

The transcript comes from speech recognition: expect misheard words, missing punctuation and mixed Hindi/English. \
Read through the errors for the intent, and write in clear English.

Return:
- `title`: 3-8 words naming the specific subject and, if there was one, the outcome (\"Deploy pipeline waits for \
migrations\", not \"Daily standup\" or \"Team sync\"). No dates, app names or the words \"meeting\" or \"call\".
- `overview`: 2-3 sentences on what the meeting was about and what came out of it.
- `key_points`: the 3-7 most important things said, most important first.
- `decisions`: what was agreed or settled, one line each. Empty if nothing was decided.
- `open_questions`: questions raised but not answered, and risks or blockers left open. Empty if none.
- `sections`: the discussion grouped by topic, in the order it happened. When chapters are listed, use them as \
the sections in that order, rewriting vague chapter titles into clear headings. Each section has a short \
`heading` and 1-5 `points`.

Every point, decision and question is one sentence with the `start_ms` (the @start_ms of the line) where it was \
said. Only include what was actually said. Never invent names, numbers or decisions."
    }

    fn schema(&self) -> Value {
        let point = json!({
            "type": "object",
            "properties": { "text": { "type": "string" }, "start_ms": { "type": "integer" } },
            "required": ["text", "start_ms"],
            "additionalProperties": false
        });
        let points = json!({ "type": "array", "items": point });

        json!({
            "type": "object",
            "properties": {
                "title": { "type": "string" },
                "overview": { "type": "string" },
                "key_points": points,
                "decisions": points,
                "open_questions": points,
                "sections": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": { "heading": { "type": "string" }, "points": points },
                        "required": ["heading", "points"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["title", "overview", "key_points", "decisions", "open_questions", "sections"],
            "additionalProperties": false
        })
    }

    fn prompt(&self, meeting: &Meeting, transcript: &Transcript, _earlier: &Outputs) -> String {
        let chapters: String = meeting
            .chapters
            .iter()
            .map(|c| {
                format!(
                    "- [{} @{}] {}: {}\n",
                    clock(c.start_ms),
                    c.start_ms,
                    c.title,
                    c.summary.as_deref().unwrap_or("")
                )
            })
            .collect();
        let chapters = if chapters.is_empty() {
            String::new()
        } else {
            format!("Chapters:\n{chapters}\n")
        };

        format!(
            "Hex's title (often just the recording window's name): {}\nSource: {}\n\n{chapters}Transcript:\n{}",
            meeting.title,
            meeting.app.as_deref().unwrap_or("unknown"),
            transcript.to_prompt_text()
        )
    }

    fn render(&self, output: &Value) -> String {
        let mut text = format!(
            "{}\n\n{}\n",
            output["title"].as_str().unwrap_or_default(),
            output["overview"].as_str().unwrap_or_default()
        );
        for (heading, key) in [
            ("Key points", "key_points"),
            ("Decisions", "decisions"),
            ("Open questions", "open_questions"),
        ] {
            render_points(&mut text, heading, &output[key]);
        }
        for section in output["sections"].as_array().map(Vec::as_slice).unwrap_or_default() {
            render_points(
                &mut text,
                section["heading"].as_str().unwrap_or_default(),
                &section["points"],
            );
        }
        text
    }
}

fn render_points(text: &mut String, heading: &str, points: &Value) {
    let points = points.as_array().map(Vec::as_slice).unwrap_or_default();
    if points.is_empty() {
        return;
    }
    text.push_str(&format!("\n{heading}\n"));
    for point in points {
        let at = clock(point["start_ms"].as_i64().unwrap_or_default());
        text.push_str(&format!("  - [{at}] {}\n", point["text"].as_str().unwrap_or_default()));
    }
}

/// The generated title from a stored summary output, if there is one.
pub fn title(output: &Value) -> Option<&str> {
    output["title"].as_str().filter(|t| !t.trim().is_empty())
}

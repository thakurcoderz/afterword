use serde_json::{Value, json};

use super::{Generator, Outputs, notes_or_transcript};
use crate::models::{Meeting, Transcript};

/// A short recap email to paste and send; prose, so it carries no timestamps.
pub struct FollowUpEmail;

impl Generator for FollowUpEmail {
    fn id(&self) -> &'static str {
        "email"
    }

    fn enabled_by_default(&self) -> bool {
        false
    }

    fn system_prompt(&self) -> &'static str {
        "You draft a short follow-up email that the person who recorded a meeting (\"You\") sends to the other \
attendees afterwards.

You get either the meeting's summary and action items as JSON, or its raw transcript. A transcript comes from \
speech recognition and may contain misheard words and mixed Hindi/English; read through the errors for the \
intent.

Write:
- `subject`: specific, under 70 characters (\"Recap: deploy pipeline waits for migrations\").
- `body`: plain text, under 180 words, ready to paste. A one-line greeting (\"Hi all,\" or the other person's \
name if there was only one), one or two sentences of recap, then the decisions and the next steps as short \
lines starting with \"- \", naming who owns each step and any due date. End with a short sign-off line such as \
\"Thanks,\" and no name.

Use a friendly, direct, professional tone. Only include what the meeting actually covered; never invent \
commitments, names or dates. Leave out small talk and anything that sounds confidential or personal."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": { "subject": { "type": "string" }, "body": { "type": "string" } },
            "required": ["subject", "body"],
            "additionalProperties": false
        })
    }

    fn prompt(&self, meeting: &Meeting, transcript: &Transcript, earlier: &Outputs) -> String {
        notes_or_transcript(meeting, transcript, earlier)
    }

    fn render(&self, output: &Value) -> String {
        format!(
            "Subject: {}\n\n{}\n",
            output["subject"].as_str().unwrap_or_default(),
            output["body"].as_str().unwrap_or_default().trim_end()
        )
    }
}

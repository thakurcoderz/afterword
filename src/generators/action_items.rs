use serde_json::{Value, json};

use super::Generator;
use crate::models::clock;

pub struct ActionItems;

impl Generator for ActionItems {
    fn id(&self) -> &'static str {
        "actions"
    }

    fn system_prompt(&self) -> &'static str {
        "You extract action items from a meeting transcript.

Each line is `[mm:ss @start_ms] Speaker: text`. `You` is the person who recorded the meeting; `Them` is everyone \
else on the call, not separated by person. Some lines start with a real name (`Priya: ...`); use it as the owner.

The transcript comes from speech recognition: expect misheard words, missing punctuation and mixed Hindi/English. \
Read through the errors for the intent, and write each item in clear English.

Rules:
- An action item is a concrete commitment or request someone has to follow up on. Skip small talk, status \
updates of finished work, and vague ideas nobody took on.
- `mine`: things You committed to or were asked to do. `theirs`: things anyone else committed to.
- List each task once, under whoever will do it. You agreeing to someone else's task (\"yes, do that\") does not \
make it Yours.
- `owner`: the person's name if it was said, otherwise \"them\".
- `due`: the deadline as said (\"Friday\", \"end of sprint\"), or null.
- `start_ms`: the @start_ms of the line where the item was agreed.
- Return empty lists when there are no action items. Never invent one."
    }

    fn schema(&self) -> Value {
        let item = |extra: Value| {
            let mut props = json!({
                "text": { "type": "string" },
                "due": { "type": ["string", "null"] },
                "start_ms": { "type": "integer" }
            });
            props
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let required: Vec<&String> = props.as_object().unwrap().keys().collect();
            json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false })
        };

        json!({
            "type": "object",
            "properties": {
                "mine": { "type": "array", "items": item(json!({})) },
                "theirs": { "type": "array", "items": item(json!({ "owner": { "type": "string" } })) }
            },
            "required": ["mine", "theirs"],
            "additionalProperties": false
        })
    }

    fn render(&self, output: &Value) -> String {
        let mut text = String::new();
        for (heading, key) in [("Mine", "mine"), ("Theirs", "theirs")] {
            text.push_str(heading);
            text.push('\n');

            let items = output[key].as_array().map(Vec::as_slice).unwrap_or_default();
            if items.is_empty() {
                text.push_str("  (none)\n");
            }
            for item in items {
                let at = clock(item["start_ms"].as_i64().unwrap_or_default());
                let owner = item["owner"].as_str().map(|o| format!("{o}: ")).unwrap_or_default();
                let due = item["due"].as_str().map(|d| format!(" (due {d})")).unwrap_or_default();
                text.push_str(&format!(
                    "  - [{at}] {owner}{}{due}\n",
                    item["text"].as_str().unwrap_or_default()
                ));
            }
        }
        text
    }
}

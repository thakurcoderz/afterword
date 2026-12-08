//! `afterword mcp`: a Model Context Protocol server over stdio, modelled on Burrow's.
//! Each tool reuses a console command and returns its text.

use std::io::{BufRead, Write};

use serde_json::{Value, json};

use crate::App;
use crate::models::GeneratorRun;
use crate::services::ModelClient;
use crate::support::{Error, Result};

const PROTOCOL_VERSION: &str = "2025-06-18";

const INSTRUCTIONS: &str = "Afterword turns finished Hex meetings into a summary, action items, a follow-up email \
and a worklog. Start with list_meetings to find a meeting id, then meeting_outputs to read what was already \
generated. run_generators sends the meeting's transcript to the configured Claude model and can take minutes.";

/// Serve until stdin closes. Nothing but protocol messages goes to `out`.
pub async fn handle<M: ModelClient>(app: &App<M>, out: &mut impl Write) -> Result<()> {
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(Error::io("stdin"))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_line(app, &line).await {
            writeln!(out, "{reply}")
                .and_then(|()| out.flush())
                .map_err(Error::io("stdout"))?;
        }
    }
    Ok(())
}

/// One JSON-RPC message in, at most one reply out (`None` for notifications).
pub async fn handle_line<M: ModelClient>(app: &App<M>, line: &str) -> Option<Value> {
    let msg: Value = match serde_json::from_str(line) {
        Ok(msg) => msg,
        Err(e) => return Some(error(&Value::Null, -32700, &e.to_string())),
    };
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        return msg.get("id").map(|id| error(id, -32600, "expected a request"));
    };
    let id = msg.get("id")?.clone();
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => ok(&id, initialize(&params)),
        "ping" => ok(&id, json!({})),
        "tools/list" => ok(&id, json!({ "tools": tools() })),
        "tools/call" => match call(app, &params).await {
            Ok(result) => ok(&id, result),
            Err(message) => error(&id, -32602, &message),
        },
        "resources/list" => ok(&id, json!({ "resources": [] })),
        "prompts/list" => ok(&id, json!({ "prompts": [] })),
        other => error(&id, -32601, &format!("unknown method {other}")),
    })
}

fn initialize(params: &Value) -> Value {
    let version = match params.get("protocolVersion").and_then(Value::as_str) {
        Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18")) => v,
        _ => PROTOCOL_VERSION,
    };
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "afterword", "title": "Afterword", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

fn tools() -> Value {
    let id = json!({ "type": "string", "description": "Meeting id from list_meetings" });
    let generators = json!({
        "type": "array", "items": { "type": "string" },
        "description": "Generator ids (summary, actions, email, worklog); when omitted, meeting_outputs shows all and run_generators runs the ones enabled in settings"
    });
    json!([
        {
            "name": "list_meetings",
            "description": "Hex meetings, newest first: id, start time, length, app, title, and the generators that already ran.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "meeting_outputs",
            "description": "What Afterword already generated for a meeting (summary, action items, email, worklog), as Markdown. Never calls the model.",
            "inputSchema": { "type": "object", "properties": { "meeting_id": id, "generators": generators }, "required": ["meeting_id"] },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "run_generators",
            "description": "Generate outputs for a finished meeting. Sends its transcript to the configured Claude model; skips generators that already ran on this transcript unless force is true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "meeting_id": id,
                    "generators": generators,
                    "model": { "type": "string", "description": "Model for this run only, instead of the saved default" },
                    "force": { "type": "boolean", "description": "Run again even if already generated" },
                },
                "required": ["meeting_id"],
            },
            "annotations": { "readOnlyHint": false, "openWorldHint": true },
        },
    ])
}

/// Protocol errors are `Err`; tool failures are results with `isError` so the agent can read them.
async fn call<M: ModelClient>(app: &App<M>, params: &Value) -> std::result::Result<Value, String> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or("tools/call needs a tool name")?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let meeting_id = args.get("meeting_id").and_then(Value::as_str);
    let generators: Vec<String> = args
        .get("generators")
        .and_then(Value::as_array)
        .map(|ids| ids.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();

    let mut out = Vec::new();
    let result = match (name, meeting_id) {
        ("list_meetings", _) => super::list::handle(app, &mut out).await,
        ("meeting_outputs", Some(id)) => outputs(app, id, &generators, &mut out).await,
        ("run_generators", Some(id)) => {
            let model = args.get("model").and_then(Value::as_str);
            let force = args.get("force").and_then(Value::as_bool).unwrap_or(false);
            super::run::handle(app, id, &generators, model, force, &mut out).await
        }
        ("meeting_outputs" | "run_generators", None) => return Err(format!("{name} needs meeting_id")),
        _ => return Err(format!("unknown tool {name}")),
    };
    Ok(match result {
        Ok(()) => text(&String::from_utf8_lossy(&out), false),
        Err(e) => text(&e.to_string(), true),
    })
}

async fn outputs<M>(app: &App<M>, meeting_id: &str, ids: &[String], out: &mut Vec<u8>) -> Result<()> {
    let runs = GeneratorRun::for_meeting(&app.db, meeting_id).await?;
    for generator in app.generators(ids)? {
        let Some(run) = runs.iter().find(|r| r.generator == generator.id()) else {
            continue;
        };
        writeln!(
            out,
            "## {} ({})\n{}\n",
            generator.id(),
            run.model,
            generator.render(&run.output)
        )
        .map_err(Error::io("buffer"))?;
    }
    if out.is_empty() {
        writeln!(out, "Nothing generated yet for {meeting_id}; use run_generators.").map_err(Error::io("buffer"))?;
    }
    Ok(())
}

fn ok(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn text(body: &str, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": body }], "isError": is_error })
}

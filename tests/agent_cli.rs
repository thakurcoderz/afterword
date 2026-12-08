use afterword::models::Setting;
use afterword::services::{Cli, parse_models, parse_reply};
use serde_json::json;

#[test]
fn a_model_setting_names_the_cli_and_optionally_its_model() {
    assert_eq!(Cli::parse("claude-haiku-5-5"), (Cli::Claude, Some("claude-haiku-5-5")));
    assert_eq!(Cli::parse("sonnet"), (Cli::Claude, Some("sonnet")));
    assert_eq!(Cli::parse("claude"), (Cli::Claude, None));
    assert_eq!(Cli::parse("codex"), (Cli::Codex, None));
    assert_eq!(Cli::parse("codex:gpt-6-luna"), (Cli::Codex, Some("gpt-6-luna")));
    assert_eq!(
        Cli::parse("agy:gemini-4-hydrogen-high"),
        (Cli::Agy, Some("gemini-4-hydrogen-high"))
    );
    assert_eq!(Cli::parse("grok"), (Cli::Grok, None));

    assert!(Setting::validate_model("codex:gpt-6-luna").is_ok());
    assert!(Setting::validate_model("codex:--yolo").is_err());
    assert!(Setting::validate_model("-codex:gpt").is_err());
}

#[test]
fn each_cli_reply_yields_the_structured_answer_or_its_error() {
    let answer = json!({ "answer": "hi" });
    let ok = |cli, stdout: serde_json::Value| parse_reply(cli, stdout.to_string().as_bytes()).unwrap();
    let err = |cli, stdout: serde_json::Value| parse_reply(cli, stdout.to_string().as_bytes()).unwrap_err().to_string();

    assert_eq!(
        ok(Cli::Claude, json!({ "is_error": false, "structured_output": answer })),
        answer
    );
    assert_eq!(ok(Cli::Codex, answer.clone()), answer);
    assert_eq!(
        ok(Cli::Agy, json!({ "status": "SUCCESS", "structured_output": answer })),
        answer
    );
    assert_eq!(
        ok(Cli::Grok, json!({ "type": "result", "structured_output": answer })),
        answer
    );

    assert!(err(Cli::Claude, json!({ "is_error": true, "result": "overloaded" })).contains("overloaded"));
    assert!(err(Cli::Agy, json!({ "status": "ERROR", "error": "empty prompt" })).contains("empty prompt"));
    assert!(err(Cli::Grok, json!({ "type": "error", "message": "Not signed in." })).contains("Not signed in."));
}

#[test]
fn model_listings_come_from_each_cli() {
    let codex = json!({ "models": [
        { "slug": "gpt-reserve", "visibility": "hide" },
        { "slug": "gpt-6-luna", "visibility": "list" },
        { "slug": "gpt-5.6-luna", "visibility": "list" },
    ]});
    let agy = "Fetching available models...\ngemini-4-hydrogen-high\tGemini 4 Hydrogen (High)\ngemini-4-hydrogen-low\tGemini 4 Hydrogen (Low)\n";
    let grok = "Default model: default\n\nAvailable models:\n  * default (default)\n    grok-5-fast\n";

    assert_eq!(
        parse_models(Cli::Codex, &codex.to_string()),
        ["gpt-6-luna", "gpt-5.6-luna"]
    );
    assert_eq!(
        parse_models(Cli::Agy, agy),
        ["gemini-4-hydrogen-high", "gemini-4-hydrogen-low"]
    );
    assert_eq!(parse_models(Cli::Grok, grok), ["grok-5-fast"]);
}

#[test]
fn ollama_models_keep_their_tag_and_namespace() {
    assert_eq!(Cli::parse("ollama:llama3.2:3b"), (Cli::Ollama, Some("llama3.2:3b")));
    assert!(Setting::validate_model("ollama:llama3.2:3b").is_ok());
    assert!(Setting::validate_model("ollama:library/qwen3:8b").is_ok());
    assert!(Setting::validate_model("ollama:-rf").is_err());
}

#[test]
fn ollama_answers_in_the_message_and_lists_pulled_models() {
    let reply = json!({ "model": "llama3.2:3b", "message": { "role": "assistant", "content": "{\"answer\":\"hi\"}" }, "done": true });
    let missing = json!({ "error": "model \"llama9\" not found, try pulling it first" });
    let tags = json!({ "models": [{ "name": "llama3.2:3b" }, { "name": "qwen3:8b" }] });

    assert_eq!(
        parse_reply(Cli::Ollama, reply.to_string().as_bytes()).unwrap(),
        json!({ "answer": "hi" })
    );
    assert!(
        parse_reply(Cli::Ollama, missing.to_string().as_bytes())
            .unwrap_err()
            .to_string()
            .contains("try pulling it first")
    );
    assert_eq!(
        parse_models(Cli::Ollama, &tags.to_string()),
        ["llama3.2:3b", "qwen3:8b"]
    );
}

#[test]
fn the_ollama_request_carries_the_schema_and_room_for_the_whole_transcript() {
    let schema = json!({ "type": "object" });
    let short = afterword::services::ollama_request("llama3.2:3b", "sys", "hi", &schema);
    let long = afterword::services::ollama_request("llama3.2:3b", "sys", &"word ".repeat(60_000), &schema);

    assert_eq!(short["format"], schema);
    assert_eq!(short["stream"], false);
    assert_eq!(short["messages"][0]["role"], "system");
    assert_eq!(short["options"]["num_ctx"], 8192);
    // 300k characters ≈ 100k tokens: the default few-thousand-token context would silently drop most of it.
    assert!(long["options"]["num_ctx"].as_u64().unwrap() > 100_000);
}

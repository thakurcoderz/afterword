use afterword::App;
use afterword::console::mcp::handle_line;
use afterword::testing::{self, FakeModel};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn call(app: &App<FakeModel>, tool: &str, arguments: Value) -> (String, bool) {
    let msg = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": arguments } });
    let reply = handle_line(app, &msg.to_string()).await.unwrap();
    let result = &reply["result"];
    (
        result["content"][0]["text"].as_str().unwrap().to_owned(),
        result["isError"].as_bool().unwrap(),
    )
}

#[sqlx::test(migrations = "database/migrations")]
async fn initialize_and_list_tools(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), json!({}));

    let init = handle_line(
        &app,
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
    )
    .await
    .unwrap();
    assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
    assert!(
        handle_line(&app, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .await
            .is_none()
    );

    let list = handle_line(&app, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
        .await
        .unwrap();
    let names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["list_meetings", "meeting_outputs", "run_generators"]);
}

#[sqlx::test(migrations = "database/migrations")]
async fn tools_list_run_and_read_outputs(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let reply =
        json!({ "mine": [{ "text": "Send the invoice report", "due": "Friday", "start_ms": 4100 }], "theirs": [] });
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply);

    let (listing, failed) = call(&app, "list_meetings", json!({})).await;
    assert!(!failed);
    assert!(listing.contains("1800000000000-11111"));

    let (empty, _) = call(&app, "meeting_outputs", json!({ "meeting_id": "1800000000000-11111" })).await;
    assert!(empty.contains("Nothing generated yet"));

    let (ran, failed) = call(
        &app,
        "run_generators",
        json!({ "meeting_id": "1800000000000-11111", "generators": ["actions"] }),
    )
    .await;
    assert!(!failed, "{ran}");

    let (outputs, _) = call(&app, "meeting_outputs", json!({ "meeting_id": "1800000000000-11111" })).await;
    assert!(
        outputs.contains("## actions") && outputs.contains("Send the invoice report"),
        "{outputs}"
    );

    let (missing, failed) = call(&app, "run_generators", json!({ "meeting_id": "nope" })).await;
    assert!(failed, "{missing}");
}

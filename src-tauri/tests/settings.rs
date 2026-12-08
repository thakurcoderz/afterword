use std::path::PathBuf;

use app_lib::testing;
use serde_json::{Value, json};
use sqlx::PgPool;

fn app(db: PgPool, out: &tempfile::TempDir) -> testing::TestApp {
    testing::create(
        db,
        out.path(),
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-claude"),
    )
}

#[sqlx::test(migrations = "../database/migrations")]
async fn settings_show_the_cheap_default_model_and_built_in_prompts(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    let settings: Value = app.invoke("settings_show", json!({})).unwrap();

    assert_eq!(settings["model"], "claude-haiku-5-5");
    let generators: Vec<&Value> = settings["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| &p["generator"])
        .collect();
    assert_eq!(
        generators,
        [&json!("summary"), &json!("actions"), &json!("email"), &json!("worklog")]
    );
    assert_eq!(settings["prompts"][0]["is_custom"], false);
}

#[sqlx::test(migrations = "../database/migrations")]
async fn the_model_can_be_switched_but_not_to_something_flag_like(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    let settings: Value = app
        .invoke("settings_update", json!({ "input": { "model": "claude-sonnet-5-5" } }))
        .unwrap();
    let error = app
        .invoke::<Value>("settings_update", json!({ "input": { "model": "--yolo" } }))
        .unwrap_err();

    assert_eq!(settings["model"], "claude-sonnet-5-5");
    assert_eq!(error, json!("invalid model id \"--yolo\""));
}

#[sqlx::test(migrations = "../database/migrations")]
async fn a_prompt_can_be_customised_and_reset(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    let custom: Value = app
        .invoke(
            "prompts_update",
            json!({ "input": { "generator": "actions", "prompt": "Backend tasks only." } }),
        )
        .unwrap();
    let reset: Value = app
        .invoke("prompts_destroy", json!({ "generator": "actions" }))
        .unwrap();

    assert_eq!(custom["prompt"], "Backend tasks only.");
    assert_eq!(custom["is_custom"], true);
    assert_eq!(reset["is_custom"], false);
    assert_eq!(reset["prompt"], reset["built_in"]);
}

#[sqlx::test(migrations = "../database/migrations")]
async fn mcp_setup_points_at_this_binary_and_installs_through_claude(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    let shown: Value = app.invoke("mcp_show", json!({})).unwrap();
    // The fake claude accepts `mcp remove/add` without touching the real ~/.claude.json.
    let stored: Value = app.invoke("mcp_store", json!({})).unwrap();

    let exe = std::env::current_exe().unwrap().display().to_string();
    assert_eq!(shown["command"], exe);
    assert_eq!(stored["command"], exe);
}

#[sqlx::test(migrations = "../database/migrations")]
async fn models_are_listed_per_cli_with_its_own_default_first(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    // Claude can't list models, so this one never starts a CLI.
    let claude: Value = app.invoke("models_index", json!({ "cli": "claude" })).unwrap();
    let unknown = app
        .invoke::<Value>("models_index", json!({ "cli": "gemini" }))
        .unwrap_err();

    assert_eq!(claude, json!(["claude", "haiku", "sonnet", "opus"]));
    assert_eq!(unknown, json!("unknown CLI \"gemini\""));
}

#[sqlx::test(migrations = "../database/migrations")]
async fn configuration_is_checked_saved_for_the_next_start_and_resettable(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);
    let entry = |entries: &Value, key: &str| {
        entries
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["key"] == key)
            .unwrap()
            .clone()
    };
    let update = |key: &str, value: &str| {
        app.invoke::<Value>("config_update", json!({ "input": { "key": key, "value": value } }))
    };
    let sqlite = format!("sqlite://{}?mode=rwc", out.path().join("next.db").display());

    let missing_folder = update("hex_dir", "/no/such/folder").unwrap_err();
    let bad_database = update("database_url", "mysql://root@localhost/x").unwrap_err();
    let saved = update("database_url", &sqlite).unwrap();
    let reset = update("database_url", "").unwrap();

    assert_eq!(missing_folder, json!("/no/such/folder is not a folder"));
    assert!(
        bad_database.as_str().unwrap().contains("unsupported database"),
        "{bad_database}"
    );
    // Checking the URL created the SQLite file and its tables; the app keeps its database until restarted.
    assert!(out.path().join("next.db").is_file());
    assert_eq!(entry(&saved, "database_url")["source"], "saved");
    assert_eq!(entry(&saved, "database_url")["pending"], json!(sqlite));
    assert_eq!(entry(&reset, "database_url")["source"], "default");
}

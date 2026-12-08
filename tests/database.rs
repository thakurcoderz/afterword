use afterword::config::{load_saved, local_database_url, save};
use afterword::console::{Cli, dispatch};
use afterword::{open_database, testing};
use clap::Parser;
use serde_json::json;

#[tokio::test]
async fn without_a_configured_url_everything_works_on_a_local_sqlite_file() {
    let root = tempfile::tempdir().unwrap();
    // The real default lives under "Application Support": the space must survive the URL.
    let dir = root.path().join("Application Support");
    std::fs::create_dir_all(&dir).unwrap();
    let url = local_database_url(&dir);
    let reply = json!({ "mine": [{ "text": "Send the report", "due": null, "start_ms": 4100 }], "theirs": [] });
    let cli = |args: &[&str]| Cli::parse_from(["afterword"].iter().chain(args));

    let app = testing::create_on(
        open_database(&url).await.unwrap(),
        &testing::fixtures("meetings"),
        &dir,
        reply.clone(),
    );
    dispatch(
        &app,
        cli(&["run", "1800000000000-11111", "--gen", "actions"]),
        &mut Vec::new(),
    )
    .await
    .unwrap();
    dispatch(&app, cli(&["model", "sonnet"]), &mut Vec::new())
        .await
        .unwrap();
    app.db.close().await;

    // A fresh connection (a restart) finds the run and the setting in the file.
    let reopened = testing::create_on(
        open_database(&url).await.unwrap(),
        &testing::fixtures("meetings"),
        &dir,
        reply,
    );
    let mut listing = Vec::new();
    dispatch(&reopened, cli(&["list"]), &mut listing).await.unwrap();

    assert!(dir.join("afterword.db").is_file());
    assert!(String::from_utf8(listing).unwrap().contains("✓ actions"));
    assert_eq!(reopened.model(None).await.unwrap(), "sonnet");
}

#[tokio::test]
async fn only_postgres_and_sqlite_urls_are_accepted() {
    let error = open_database("mysql://root@localhost/afterword").await.unwrap_err();

    assert!(error.to_string().contains("unsupported database \"mysql\""), "{error}");
}

#[test]
fn saved_settings_live_in_a_private_config_file_until_reset() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("afterword/config.json");

    assert!(load_saved(&file).unwrap().is_empty());
    save(&file, "database_url", Some("postgres://me:secret@db.example/afterword")).unwrap();
    save(&file, "hex_dir", Some("/Volumes/Notes/hex")).unwrap();
    let mode = std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&file).unwrap().permissions());
    let after_reset = save(&file, "database_url", None).unwrap();

    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(after_reset.get("database_url"), None);
    assert_eq!(
        load_saved(&file).unwrap().get("hex_dir").map(String::as_str),
        Some("/Volumes/Notes/hex")
    );
    assert!(save(&file, "home_dir", Some("/")).is_err());
}

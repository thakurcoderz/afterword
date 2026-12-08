use afterword::App;
use afterword::console::{Cli, dispatch};
use afterword::generators::{ActionItems, Generator};
use afterword::support::Error;
use afterword::testing::{self, FakeModel};
use clap::Parser;
use serde_json::json;
use sqlx::PgPool;

async fn cli(app: &App<FakeModel>, args: &[&str]) -> Result<String, Error> {
    let mut out = Vec::new();
    dispatch(app, Cli::parse_from(["afterword"].iter().chain(args)), &mut out).await?;
    Ok(String::from_utf8(out).unwrap())
}

#[sqlx::test(migrations = "database/migrations")]
async fn a_custom_prompt_is_used_until_it_is_reset(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(
        db,
        &testing::fixtures("meetings"),
        out.path(),
        json!({ "mine": [], "theirs": [] }),
    );
    let file = out.path().join("prompt.txt");
    std::fs::write(&file, "  Only list tasks for the backend team.\n").unwrap();

    assert!(
        cli(&app, &["prompt", "actions"])
            .await
            .unwrap()
            .contains("(built-in, enabled)")
    );
    let shown = cli(&app, &["prompt", "actions", "--set", file.to_str().unwrap()])
        .await
        .unwrap();
    assert!(
        shown.contains("(custom, enabled)\n\nOnly list tasks for the backend team."),
        "{shown}"
    );
    assert_eq!(
        app.system_prompt(&ActionItems).await.unwrap(),
        "Only list tasks for the backend team."
    );

    cli(&app, &["prompt", "actions", "--reset"]).await.unwrap();
    assert_eq!(
        app.system_prompt(&ActionItems).await.unwrap(),
        ActionItems.system_prompt()
    );
}

#[sqlx::test(migrations = "database/migrations")]
async fn empty_prompts_and_unknown_generators_are_rejected(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), json!({}));
    let file = out.path().join("empty.txt");
    std::fs::write(&file, " \n").unwrap();

    assert!(matches!(
        cli(&app, &["prompt", "actions", "--set", file.to_str().unwrap()]).await,
        Err(Error::EmptyPrompt)
    ));
    assert!(matches!(
        cli(&app, &["prompt", "poems"]).await,
        Err(Error::UnknownGenerator(_))
    ));
}

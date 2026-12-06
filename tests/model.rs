use afterword::App;
use afterword::console::{Cli, dispatch};
use afterword::support::Error;
use afterword::testing::{self, FakeModel};
use clap::Parser;
use serde_json::json;
use sqlx::PgPool;

const MEETING: &str = "1800000000000-11111";

async fn cli(app: &App<FakeModel>, args: &[&str]) -> Result<String, Error> {
    let mut out = Vec::new();
    dispatch(app, Cli::parse_from(["afterword"].iter().chain(args)), &mut out).await?;
    Ok(String::from_utf8(out).unwrap())
}

fn app(db: PgPool, out: &tempfile::TempDir) -> App<FakeModel> {
    testing::create(
        db,
        &testing::fixtures("meetings"),
        out.path(),
        json!({ "mine": [], "theirs": [] }),
    )
}

fn models_used(app: &App<FakeModel>) -> Vec<String> {
    app.model
        .prompts
        .lock()
        .unwrap()
        .iter()
        .map(|(model, _)| model.clone())
        .collect()
}

#[sqlx::test(migrations = "database/migrations")]
async fn the_cheap_model_is_the_default(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    assert!(
        cli(&app, &["model"])
            .await
            .unwrap()
            .starts_with("default model: claude-haiku-5-5")
    );
    cli(&app, &["run", MEETING, "--gen", "actions"]).await.unwrap();

    assert_eq!(models_used(&app), ["claude-haiku-5-5"]);
}

#[sqlx::test(migrations = "database/migrations")]
async fn a_saved_model_is_used_by_later_runs(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    cli(&app, &["model", "claude-sonnet-5-5"]).await.unwrap();
    cli(&app, &["run", MEETING, "--gen", "actions"]).await.unwrap();

    assert_eq!(models_used(&app), ["claude-sonnet-5-5"]);
}

#[sqlx::test(migrations = "database/migrations")]
async fn switching_models_re_runs_the_same_transcript(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    cli(&app, &["run", MEETING, "--gen", "actions"]).await.unwrap();
    let printed = cli(
        &app,
        &["run", MEETING, "--gen", "actions", "--model", "claude-opus-5-5"],
    )
    .await
    .unwrap();
    cli(
        &app,
        &["run", MEETING, "--gen", "actions", "--model", "claude-opus-5-5"],
    )
    .await
    .unwrap();

    assert!(printed.contains("## actions (claude-opus-5-5, generated)"), "{printed}");
    assert_eq!(models_used(&app), ["claude-haiku-5-5", "claude-opus-5-5"]);
}

#[sqlx::test(migrations = "database/migrations")]
async fn a_model_id_that_looks_like_a_flag_is_rejected(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = app(db, &out);

    assert!(matches!(
        cli(&app, &["model", "--", "--dangerously-skip-permissions"]).await,
        Err(Error::InvalidModel(_))
    ));
    assert!(matches!(
        cli(&app, &["run", MEETING, "--model=-x"]).await,
        Err(Error::InvalidModel(_))
    ));
    assert!(models_used(&app).is_empty());
}

use afterword::console::{Cli, dispatch};
use afterword::support::Error;
use afterword::testing;
use clap::Parser;
use serde_json::json;
use sqlx::PgPool;

async fn list(app: &afterword::App<testing::FakeModel>) -> Result<String, Error> {
    let mut out = Vec::new();
    dispatch(app, Cli::parse_from(["afterword", "list"]), &mut out).await?;
    Ok(String::from_utf8(out).unwrap())
}

#[sqlx::test(migrations = "database/migrations")]
async fn listing_shows_every_meeting_newest_first(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), json!({}));

    let ids: Vec<String> = list(&app)
        .await
        .unwrap()
        .lines()
        .map(|l| l.split_whitespace().next().unwrap().to_owned())
        .collect();

    assert_eq!(ids, ["1810000000000-22222", "1800000000000-11111", "wispr-aaaa-bbbb"]);
}

#[sqlx::test(migrations = "database/migrations")]
async fn listing_marks_live_meetings_and_finished_generators(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(
        db,
        &testing::fixtures("meetings"),
        out.path(),
        json!({ "mine": [], "theirs": [] }),
    );
    let mut sink = Vec::new();
    dispatch(
        &app,
        Cli::parse_from(["afterword", "run", "wispr-aaaa-bbbb"]),
        &mut sink,
    )
    .await
    .unwrap();

    let listing = list(&app).await.unwrap();

    assert!(
        listing
            .lines()
            .any(|l| l.starts_with("1810000000000-22222") && l.contains("[in progress]"))
    );
    assert!(
        listing
            .lines()
            .any(|l| l.starts_with("wispr-aaaa-bbbb") && l.ends_with("✓ actions,email,summary,worklog"))
    );
}

#[sqlx::test(migrations = "database/migrations")]
async fn listing_fails_loudly_on_an_unknown_schema_version(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("unknown-schema"), out.path(), json!({}));

    let error = list(&app).await.unwrap_err();

    assert!(
        matches!(error, Error::UnsupportedSchema { version: Some(2), .. }),
        "{error}"
    );
}

#[sqlx::test(migrations = "database/migrations")]
async fn a_generated_title_only_replaces_a_bare_meet_code(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let reply = json!({ "title": "Invoices due Friday", "overview": "", "sections": [] });
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply);
    for id in ["wispr-aaaa-bbbb", "1800000000000-11111"] {
        let cli = Cli::parse_from(["afterword", "run", id, "--gen", "summary"]);
        dispatch(&app, cli, &mut Vec::new()).await.unwrap();
    }

    let listing = list(&app).await.unwrap();
    let line = |id: &str| listing.lines().find(|l| l.starts_with(id)).unwrap().to_owned();

    assert!(line("1800000000000-11111").contains("Invoices due Friday"), "{listing}");
    assert!(line("wispr-aaaa-bbbb").contains("Pipeline chat"), "{listing}");
    assert!(
        line("1810000000000-22222").contains("Live call") && !listing.contains("recording"),
        "{listing}"
    );
}

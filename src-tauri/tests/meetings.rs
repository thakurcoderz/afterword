use std::path::PathBuf;

use app_lib::testing;
use serde_json::{Value, json};
use sqlx::PgPool;

fn fake_claude() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-claude")
}

#[sqlx::test(migrations = "../database/migrations")]
async fn meetings_are_listed_newest_first_with_their_finished_generators(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, out.path(), &fake_claude());
    app.invoke::<Value>(
        "generator_runs_store",
        json!({ "id": "wispr-aaaa-bbbb", "force": false }),
    )
    .unwrap();

    let rows: Vec<Value> = app.invoke("meetings_index", json!({})).unwrap();

    let ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["1810000000000-22222", "1800000000000-11111", "wispr-aaaa-bbbb"]);
    assert_eq!(rows[2]["generators"], json!(["actions", "email", "summary", "worklog"]));
    // The Wispr call keeps its real title; a generated one only stands in for an unnamed Meet call.
    assert_eq!(rows[2]["display_title"], "Pipeline chat");
    assert_eq!(rows[1]["display_title"], "abc-defg-hij");
}

#[sqlx::test(migrations = "../database/migrations")]
async fn running_a_meeting_stores_outputs_shown_on_the_meeting(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, out.path(), &fake_claude());

    let results: Vec<Value> = app
        .invoke(
            "generator_runs_store",
            json!({ "id": "1800000000000-11111", "force": false }),
        )
        .unwrap();
    let detail: Value = app
        .invoke("meetings_show", json!({ "id": "1800000000000-11111" }))
        .unwrap();

    assert_eq!(results[0]["generated"], true);
    assert_eq!(results[0]["run"]["model"], "claude-haiku-5-5");
    assert_eq!(detail["display_title"], "Tax rounding fix");
    // The fake cited 9100; it snaps to the real line at 9000.
    assert_eq!(
        detail["runs"][0]["output"]["theirs"][0],
        json!({ "text": "Fix tax rounding", "owner": "Asha", "due": null, "start_ms": 9000 })
    );
}

#[sqlx::test(migrations = "../database/migrations")]
async fn errors_reach_the_frontend_as_messages(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, out.path(), &fake_claude());

    let missing = app
        .invoke::<Value>("meetings_show", json!({ "id": "nope-1" }))
        .unwrap_err();
    let live = app
        .invoke::<Value>(
            "generator_runs_store",
            json!({ "id": "1810000000000-22222", "force": false }),
        )
        .unwrap_err();

    assert_eq!(missing, json!("meeting nope-1 not found"));
    assert_eq!(live, json!("meeting 1810000000000-22222 is not complete yet"));
}

#[sqlx::test(migrations = "../database/migrations")]
async fn transcripts_can_be_searched_and_speakers_read_as_you_and_them(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, out.path(), &fake_claude());

    let hits: Vec<Value> = app.invoke("searches_index", json!({ "query": "friday" })).unwrap();

    assert_eq!(
        hits[0],
        json!({ "meeting_id": "1800000000000-11111", "start_ms": 0, "speaker": "Them", "text": "Can you send the invoice report by Friday?" })
    );
    assert_eq!(hits[1]["speaker"], "You");
}

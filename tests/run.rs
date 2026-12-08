use afterword::App;
use afterword::console::{Cli, dispatch};
use afterword::models::GeneratorRun;
use afterword::support::Error;
use afterword::testing::{self, FakeModel};
use clap::Parser;
use serde_json::{Value, json};
use sqlx::PgPool;

fn reply() -> Value {
    json!({
        "mine": [{ "text": "Send the invoice report", "due": "Friday", "start_ms": 4100 }],
        "theirs": [{ "text": "Fix tax rounding", "owner": "them", "due": null, "start_ms": 999_999 }],
        "title": "Invoice report due Friday",
        "overview": "Late invoices and a tax rounding bug.",
        "key_points": [{ "text": "Invoices are late", "start_ms": 0 }],
        "decisions": [{ "text": "Report goes out Friday", "start_ms": 4100 }],
        "open_questions": [],
        "sections": [{ "heading": "Invoices", "points": [{ "text": "Report owed by Friday", "start_ms": 4100 }] }],
        "subject": "Recap: invoice report",
        "body": "Hi all,\n\n- Report goes out Friday\n\nThanks,",
        "entries": [{ "text": "Agreed to send the invoice report Friday.", "start_ms": 4100 }]
    })
}

async fn run(app: &App<FakeModel>, args: &[&str]) -> Result<String, Error> {
    let mut out = Vec::new();
    let argv = ["afterword", "run"].into_iter().chain(args.iter().copied());
    dispatch(app, Cli::parse_from(argv), &mut out).await?;
    Ok(String::from_utf8(out).unwrap())
}

#[sqlx::test(migrations = "database/migrations")]
async fn running_action_items_writes_the_file_and_records_the_run(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db.clone(), &testing::fixtures("meetings"), out.path(), reply());

    let printed = run(&app, &["1800000000000-11111", "--gen", "actions"]).await.unwrap();

    assert!(
        printed.contains("  - [00:04] Send the invoice report (due Friday)"),
        "{printed}"
    );
    let file: Value =
        serde_json::from_slice(&std::fs::read(out.path().join("1800000000000-11111/actions.json")).unwrap()).unwrap();
    assert_eq!(file["mine"][0]["text"], "Send the invoice report");
    let stored = GeneratorRun::find(&app.db, "1800000000000-11111", "actions")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.model, "claude-haiku-5-5");
    assert_eq!(stored.output, file);
}

#[sqlx::test(migrations = "database/migrations")]
async fn cited_timestamps_snap_to_real_transcript_lines(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    run(&app, &["1800000000000-11111"]).await.unwrap();

    let file: Value =
        serde_json::from_slice(&std::fs::read(out.path().join("1800000000000-11111/actions.json")).unwrap()).unwrap();
    assert_eq!(file["mine"][0]["start_ms"], 4000);
    assert_eq!(file["theirs"][0]["start_ms"], 9000);
}

#[sqlx::test(migrations = "database/migrations")]
async fn the_prompt_names_speakers_and_cites_start_ms(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    run(&app, &["1800000000000-11111"]).await.unwrap();

    let (_, prompt) = app.model.prompts.lock().unwrap()[0].clone();
    assert!(
        prompt.contains("[00:00 @0] Them: Can you send the invoice report by Friday?"),
        "{prompt}"
    );
    assert!(
        prompt.contains("[00:04 @4000] You: Yes, I'll send the in voice report Friday."),
        "{prompt}"
    );
}

#[sqlx::test(migrations = "database/migrations")]
async fn an_unchanged_transcript_is_not_sent_to_the_model_again(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    run(&app, &["1800000000000-11111"]).await.unwrap();
    let second = run(&app, &["1800000000000-11111"]).await.unwrap();
    run(&app, &["1800000000000-11111", "--force"]).await.unwrap();

    assert!(second.contains("already ran on this transcript"), "{second}");
    // Summary and action items (the default), run twice (the middle run reused every output).
    assert_eq!(app.model.prompts.lock().unwrap().len(), 4);
}

#[sqlx::test(migrations = "database/migrations")]
async fn meetings_that_are_still_recording_are_not_run(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    let error = run(&app, &["1810000000000-22222"]).await.unwrap_err();

    assert!(matches!(error, Error::MeetingInProgress(_)), "{error}");
    assert!(app.model.prompts.lock().unwrap().is_empty());
}

#[sqlx::test(migrations = "database/migrations")]
async fn bad_meeting_ids_and_generators_are_rejected(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    assert!(matches!(
        run(&app, &["../unknown-schema/future-1"]).await,
        Err(Error::InvalidMeetingId(_))
    ));
    assert!(matches!(run(&app, &["nope-1"]).await, Err(Error::MeetingNotFound(_))));
    assert!(matches!(
        run(&app, &["1800000000000-11111", "--gen", "poems"]).await,
        Err(Error::UnknownGenerator(_))
    ));
}

#[sqlx::test(migrations = "database/migrations")]
async fn the_summary_gives_a_title_key_points_and_decisions_using_hex_chapters(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    let printed = run(&app, &["1800000000000-11111", "--gen", "summary"]).await.unwrap();

    assert!(
        printed.contains("Invoice report due Friday\n\nLate invoices and a tax rounding bug."),
        "{printed}"
    );
    assert!(
        printed.contains("Decisions\n  - [00:04] Report goes out Friday"),
        "{printed}"
    );
    assert!(!printed.contains("Open questions"), "{printed}");
    let (_, prompt) = app.model.prompts.lock().unwrap()[0].clone();
    assert!(
        prompt.contains("Chapters:\n- [00:00 @0] invoices: Late invoices."),
        "{prompt}"
    );
}

#[sqlx::test(migrations = "database/migrations")]
async fn the_email_and_worklog_are_written_from_the_summary_not_the_transcript(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    let printed = run(&app, &["1800000000000-11111", "--gen", "summary,actions,email,worklog"])
        .await
        .unwrap();

    assert!(
        printed.contains("Subject: Recap: invoice report\n\nHi all,"),
        "{printed}"
    );
    assert!(
        printed.contains("- [00:04] Agreed to send the invoice report Friday."),
        "{printed}"
    );
    let prompts = app.model.prompts.lock().unwrap();
    for (_, prompt) in &prompts[2..] {
        assert!(
            prompt.contains("Summary:\n{") && prompt.contains("Action items:\n{"),
            "{prompt}"
        );
        assert!(!prompt.contains("Transcript:"), "{prompt}");
    }
}

#[sqlx::test(migrations = "database/migrations")]
async fn without_a_summary_the_email_falls_back_to_the_transcript(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());

    run(&app, &["1800000000000-11111", "--gen", "email"]).await.unwrap();

    let (_, prompt) = app.model.prompts.lock().unwrap()[0].clone();
    assert!(prompt.contains("Transcript:\n[00:00 @0] Them:"), "{prompt}");
    assert!(!prompt.contains("Summary:"), "{prompt}");
}

#[sqlx::test(migrations = "database/migrations")]
async fn a_plain_run_covers_only_the_enabled_generators(db: PgPool) {
    let out = tempfile::tempdir().unwrap();
    let app = testing::create(db, &testing::fixtures("meetings"), out.path(), reply());
    let ran = |printed: &str| -> Vec<String> {
        printed
            .lines()
            .filter_map(|l| l.strip_prefix("## "))
            .map(|l| l.split_whitespace().next().unwrap().to_owned())
            .collect()
    };
    let first = run(&app, &["1800000000000-11111"]).await.unwrap();
    for args in [
        ["afterword", "prompt", "email", "--enable"],
        ["afterword", "prompt", "actions", "--disable"],
    ] {
        dispatch(&app, Cli::parse_from(args), &mut Vec::new()).await.unwrap();
    }
    let second = run(&app, &["1800000000000-11111"]).await.unwrap();

    assert_eq!(ran(&first), ["summary", "actions"]);
    assert_eq!(ran(&second), ["summary", "email"]);
}

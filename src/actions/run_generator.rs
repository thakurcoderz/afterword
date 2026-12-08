use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::App;
use crate::generators::{Generator, Outputs};
use crate::models::{GeneratorRun, Meeting, Transcript};
use crate::services::ModelClient;
use crate::support::{Error, Result};

#[derive(Debug, Clone, Serialize)]
pub struct RunResult {
    pub run: GeneratorRun,
    /// False when the stored output was reused because nothing changed.
    pub generated: bool,
}

/// Runs the requested generators (the enabled ones when empty) on one finished meeting, one model call at a time.
pub async fn run_meeting<M: ModelClient>(
    app: &App<M>,
    id: &str,
    generator_ids: &[String],
    model: Option<&str>,
    force: bool,
) -> Result<(Meeting, Vec<RunResult>)> {
    let generators = app.generators_to_run(generator_ids).await?;
    let model = app.model(model).await?;
    let meeting = Meeting::find(&app.config.hex_dir, id)?;
    if !meeting.is_complete() {
        return Err(Error::MeetingInProgress(meeting.id));
    }
    let transcript = meeting.transcript()?;

    // Earlier outputs only count while they still describe this transcript.
    let mut outputs: Outputs = GeneratorRun::for_meeting(&app.db, &meeting.id)
        .await?
        .into_iter()
        .filter(|run| run.transcript_sha256 == transcript.sha256)
        .map(|run| (run.generator, run.output.0))
        .collect();

    let mut results = Vec::new();
    for generator in generators {
        let result = run_generator(app, &meeting, &transcript, &outputs, generator, &model, force).await?;
        outputs.insert(result.run.generator.clone(), result.run.output.0.clone());
        results.push(result);
    }
    Ok((meeting, results))
}

/// Runs one generator on one meeting, unless this model already did it for the same transcript.
pub async fn run_generator<M: ModelClient>(
    app: &App<M>,
    meeting: &Meeting,
    transcript: &Transcript,
    earlier: &Outputs,
    generator: &dyn Generator,
    model: &str,
    force: bool,
) -> Result<RunResult> {
    if let Some(run) = GeneratorRun::find(&app.db, &meeting.id, generator.id()).await?
        && run.transcript_sha256 == transcript.sha256
        && run.model == model
        && !force
    {
        return Ok(RunResult { run, generated: false });
    }

    let user = generator.prompt(meeting, transcript, earlier);
    let mut output = app
        .model
        .complete(model, &app.system_prompt(generator).await?, &user, &generator.schema())
        .await?;
    snap_timestamps(&mut output, transcript);

    let dir = app.config.output_dir.join(&meeting.id);
    write_atomically(
        &dir,
        &format!("{}.json", generator.id()),
        &serde_json::to_vec_pretty(&output)?,
    )?;

    let run = GeneratorRun::save(&app.db, &meeting.id, generator.id(), model, &transcript.sha256, &output).await?;
    Ok(RunResult { run, generated: true })
}

fn snap_timestamps(value: &mut Value, transcript: &Transcript) {
    match value {
        Value::Object(map) => {
            for (key, child) in map.iter_mut() {
                match (key.as_str(), child.as_i64().and_then(|ms| transcript.snap(ms))) {
                    ("start_ms", Some(snapped)) => *child = snapped.into(),
                    _ => snap_timestamps(child, transcript),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| snap_timestamps(item, transcript)),
        _ => {}
    }
}

fn write_atomically(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    fs::create_dir_all(dir).map_err(Error::io(dir))?;
    let tmp = dir.join(format!(".{name}.tmp"));
    fs::write(&tmp, bytes).map_err(Error::io(&tmp))?;
    fs::rename(&tmp, dir.join(name)).map_err(Error::io(dir))
}

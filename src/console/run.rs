use std::io::Write;

use crate::App;
use crate::actions::run_meeting;
use crate::services::ModelClient;
use crate::support::{Error, Result};

pub async fn handle<M: ModelClient>(
    app: &App<M>,
    id: &str,
    generator_ids: &[String],
    model: Option<&str>,
    force: bool,
    out: &mut impl Write,
) -> Result<()> {
    let (meeting, results) = run_meeting(app, id, generator_ids, model, force).await?;

    writeln!(out, "{}\n", meeting.title).map_err(Error::io("stdout"))?;
    for (generator, result) in app.generators_to_run(generator_ids).await?.into_iter().zip(results) {
        let note = if result.generated {
            "generated"
        } else {
            "already ran on this transcript"
        };
        let file = app
            .config
            .output_dir
            .join(&meeting.id)
            .join(format!("{}.json", generator.id()));

        writeln!(out, "## {} ({}, {note})", generator.id(), result.run.model).map_err(Error::io("stdout"))?;
        writeln!(out, "{}{}\n", generator.render(&result.run.output), file.display()).map_err(Error::io("stdout"))?;
    }
    Ok(())
}

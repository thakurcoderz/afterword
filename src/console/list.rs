use std::collections::HashMap;
use std::io::Write;

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::App;
use crate::generators::summary;
use crate::models::{GeneratorRun, Meeting};
use crate::support::{Error, Result};

pub async fn handle<M>(app: &App<M>, out: &mut impl Write) -> Result<()> {
    let meetings = Meeting::all(&app.config.hex_dir)?;

    let mut done: HashMap<String, Vec<String>> = HashMap::new();
    let mut titles: HashMap<String, String> = HashMap::new();
    for run in GeneratorRun::all(&app.db).await? {
        if let Some(title) = summary::title(&run.output) {
            titles.insert(run.meeting_id.clone(), title.to_owned());
        }
        done.entry(run.meeting_id).or_default().push(run.generator);
    }

    let tz = TimeZone::system();
    for meeting in meetings {
        let when = Timestamp::from_millisecond(meeting.created_at_ms)
            .map(|t| t.to_zoned_datetime(tz.clone()).strftime("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
        let minutes = meeting.duration_ms.unwrap_or_default() / 60_000;
        let state = if meeting.is_complete() { "" } else { " [in progress]" };
        let generators = done
            .get(&meeting.id)
            .map(|g| format!(" ✓ {}", g.join(",")))
            .unwrap_or_default();

        writeln!(
            out,
            "{}  {when}  {minutes:>3}m  {:<26}  {}{state}{generators}",
            meeting.id,
            meeting.app.as_deref().unwrap_or("-"),
            meeting.display_title(titles.get(&meeting.id).map(String::as_str))
        )
        .map_err(Error::io("stdout"))?;
    }
    Ok(())
}

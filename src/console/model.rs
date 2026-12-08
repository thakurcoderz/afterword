use std::io::Write;

use crate::App;
use crate::support::{Error, Result};

pub async fn handle<M>(app: &App<M>, id: Option<&str>, out: &mut impl Write) -> Result<()> {
    if let Some(id) = id {
        app.save_model(id).await?;
    }

    let current = app.model(None).await?;
    writeln!(out, "default model: {current}").map_err(Error::io("stdout"))?;
    writeln!(
        out,
        "  claude, codex, agy or grok: that CLI with its own default model\n  \
         <cli>:<model> (e.g. codex:gpt-6-luna): a model through that CLI\n  \
         haiku, sonnet, opus or a full Claude id: Claude Code\n\
         The app's Settings → Model lists what each installed CLI offers right now."
    )
    .map_err(Error::io("stdout"))
}

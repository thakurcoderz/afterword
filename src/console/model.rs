use std::io::Write;

use crate::App;
use crate::models::Setting;
use crate::support::{Error, Result};

pub async fn handle<M>(app: &App<M>, id: Option<&str>, out: &mut impl Write) -> Result<()> {
    if let Some(id) = id {
        app.save_model(id).await?;
    }

    let current = app.model(None).await?;
    writeln!(out, "default model: {current}").map_err(Error::io("stdout"))?;
    for known in Setting::KNOWN_MODELS.iter().filter(|k| **k != current) {
        writeln!(out, "  also: {known}").map_err(Error::io("stdout"))?;
    }
    Ok(())
}

use std::io::{Read, Write};
use std::path::Path;

use crate::App;
use crate::support::{Error, Result};

pub async fn handle<M>(
    app: &App<M>,
    generator_id: &str,
    set: Option<&Path>,
    reset: bool,
    enabled: Option<bool>,
    out: &mut impl Write,
) -> Result<()> {
    if let Some(enabled) = enabled {
        app.save_enabled(generator_id, enabled).await?;
    }
    let setting = match (set, reset) {
        (Some(path), _) => app.save_prompt(generator_id, Some(&read_prompt(path)?)).await?,
        (None, true) => app.save_prompt(generator_id, None).await?,
        (None, false) => app.prompt_setting_for(generator_id).await?,
    };

    let source = if setting.is_custom { "custom" } else { "built-in" };
    let state = if setting.enabled { "enabled" } else { "disabled" };
    writeln!(
        out,
        "# {} system prompt ({source}, {state})\n\n{}",
        setting.generator, setting.prompt
    )
    .map_err(Error::io("stdout"))
}

fn read_prompt(path: &Path) -> Result<String> {
    if path == Path::new("-") {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map_err(Error::io("stdin"))?;
        return Ok(text);
    }
    std::fs::read_to_string(path).map_err(Error::io(path))
}

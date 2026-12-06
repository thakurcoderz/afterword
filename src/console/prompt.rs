use std::io::{Read, Write};
use std::path::Path;

use crate::App;
use crate::support::{Error, Result};

pub async fn handle<M>(
    app: &App<M>,
    generator_id: &str,
    set: Option<&Path>,
    reset: bool,
    out: &mut impl Write,
) -> Result<()> {
    let setting = match (set, reset) {
        (Some(path), _) => app.save_prompt(generator_id, Some(&read_prompt(path)?)).await?,
        (None, true) => app.save_prompt(generator_id, None).await?,
        (None, false) => {
            let generator = app.generators(&[generator_id.to_owned()])?[0];
            app.prompt_settings()
                .await?
                .into_iter()
                .find(|p| p.generator == generator.id())
                .expect("registered")
        }
    };

    let source = if setting.is_custom { "custom" } else { "built-in" };
    writeln!(
        out,
        "# {} system prompt ({source})\n\n{}",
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

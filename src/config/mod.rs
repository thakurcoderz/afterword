use std::env;
use std::path::{Path, PathBuf};

use crate::support::{Error, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub hex_dir: PathBuf,
    pub output_dir: PathBuf,
    pub database_url: String,
    pub claude_bin: String,
    /// Used when no model is saved in settings.
    pub default_model: String,
    pub scratch_dir: PathBuf,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let home = PathBuf::from(env::var_os("HOME").ok_or(Error::NoHome)?);
        let support = home.join("Library/Application Support");

        Ok(Self {
            hex_dir: path_or("AFTERWORD_HEX_DIR", support.join("hex/meetings")),
            output_dir: path_or("AFTERWORD_OUTPUT_DIR", support.join("afterword")),
            database_url: env::var("AFTERWORD_DATABASE_URL")
                .unwrap_or_else(|_| "postgres://postgres@127.0.0.1:5432/afterword".into()),
            claude_bin: env::var("AFTERWORD_CLAUDE_BIN").unwrap_or_else(|_| find_claude(&home)),
            default_model: env::var("AFTERWORD_MODEL").unwrap_or_else(|_| "claude-haiku-5-5".into()),
            scratch_dir: env::temp_dir(),
        })
    }
}

/// Apps opened from Finder get a minimal PATH without ~/.local/bin, so also look where the CLI installs itself.
pub fn find_claude(home: &Path) -> String {
    let on_path = env::var_os("PATH")
        .into_iter()
        .flat_map(|p| env::split_paths(&p).collect::<Vec<_>>());
    let usual = [
        home.join(".local/bin"),
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
    ];

    on_path
        .chain(usual)
        .map(|dir| dir.join("claude"))
        .find(|bin| bin.is_file())
        .map_or_else(|| "claude".into(), |bin| bin.display().to_string())
}

fn path_or(key: &str, default: PathBuf) -> PathBuf {
    env::var_os(key).map(PathBuf::from).unwrap_or(default)
}

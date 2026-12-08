use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

use crate::support::{Error, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub hex_dir: PathBuf,
    pub output_dir: PathBuf,
    pub database_url: String,
    /// Where the settings page saves what must be known before the database opens (see `KEYS`).
    pub config_file: PathBuf,
    pub claude_bin: String,
    pub codex_bin: String,
    pub agy_bin: String,
    pub grok_bin: String,
    /// Where Ollama's API listens; anywhere but this Mac means transcripts go there.
    pub ollama_url: String,
    /// Used when no model is saved in settings.
    pub default_model: String,
    pub scratch_dir: PathBuf,
}

/// What `config.json` can set, each with the environment variable that overrides it.
pub const KEYS: [(&str, &str); 8] = [
    ("database_url", "AFTERWORD_DATABASE_URL"),
    ("hex_dir", "AFTERWORD_HEX_DIR"),
    ("output_dir", "AFTERWORD_OUTPUT_DIR"),
    ("claude_bin", "AFTERWORD_CLAUDE_BIN"),
    ("codex_bin", "AFTERWORD_CODEX_BIN"),
    ("agy_bin", "AFTERWORD_AGY_BIN"),
    ("grok_bin", "AFTERWORD_GROK_BIN"),
    ("ollama_url", "AFTERWORD_OLLAMA_URL"),
];

/// Values saved from the settings page, by key.
pub type Saved = BTreeMap<String, String>;

impl Config {
    pub fn from_env() -> Result<Self> {
        let home = home()?;
        let config_file = config_file(&home);
        let saved = load_saved(&config_file)?;
        let defaults = defaults(&home);
        // An environment variable wins, then what was saved in Settings, then the default.
        let value = |key: &str| {
            let var = KEYS
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, var)| *var)
                .expect("known key");
            env::var(var)
                .ok()
                .or_else(|| saved.get(key).cloned())
                .unwrap_or_else(|| defaults[key].clone())
        };

        Ok(Self {
            hex_dir: value("hex_dir").into(),
            output_dir: value("output_dir").into(),
            database_url: value("database_url"),
            config_file,
            claude_bin: value("claude_bin"),
            codex_bin: value("codex_bin"),
            agy_bin: value("agy_bin"),
            grok_bin: value("grok_bin"),
            ollama_url: value("ollama_url"),
            default_model: env::var("AFTERWORD_MODEL").unwrap_or_else(|_| "claude-haiku-5-5".into()),
            scratch_dir: env::temp_dir(),
        })
    }
}

pub fn home() -> Result<PathBuf> {
    Ok(PathBuf::from(env::var_os("HOME").ok_or(Error::NoHome)?))
}

pub fn config_file(home: &Path) -> PathBuf {
    home.join("Library/Application Support/afterword/config.json")
}

/// What each key falls back to when neither the environment nor Settings sets it.
pub fn defaults(home: &Path) -> BTreeMap<&'static str, String> {
    let support = home.join("Library/Application Support");
    BTreeMap::from([
        ("database_url", local_database_url(&support.join("afterword"))),
        ("hex_dir", support.join("hex/meetings").display().to_string()),
        ("output_dir", support.join("afterword").display().to_string()),
        ("claude_bin", find_cli(home, "claude")),
        ("codex_bin", find_cli(home, "codex")),
        ("agy_bin", find_cli(home, "agy")),
        ("grok_bin", find_cli(home, "grok")),
        ("ollama_url", "http://127.0.0.1:11434".into()),
    ])
}

/// Apps opened from Finder get a minimal PATH without ~/.local/bin, so also look where the CLIs install themselves.
/// Falls back to the bare name, which fails with a clear "could not start" when that CLI isn't installed.
pub fn find_cli(home: &Path, name: &str) -> String {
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
        .map(|dir| dir.join(name))
        .find(|bin| bin.is_file())
        .map_or_else(|| name.into(), |bin| bin.display().to_string())
}

/// The SQLite database used when no URL is configured; `mode=rwc` creates the file on first use.
pub fn local_database_url(dir: &Path) -> String {
    format!("sqlite://{}?mode=rwc", dir.join("afterword.db").display())
}

/// What the settings page saved; missing file means nothing saved yet.
pub fn load_saved(config_file: &Path) -> Result<Saved> {
    let text = match std::fs::read_to_string(config_file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Saved::new()),
        Err(e) => {
            return Err(Error::Io {
                path: config_file.into(),
                source: e,
            });
        }
    };
    let mut saved: Saved = serde_json::from_str(&text).map_err(|source| Error::Parse {
        path: config_file.into(),
        source,
    })?;
    saved.retain(|key, value| KEYS.iter().any(|(k, _)| k == key) && !value.is_empty());
    Ok(saved)
}

/// Saves one key for the next start; `None` goes back to its default.
pub fn save(config_file: &Path, key: &str, value: Option<&str>) -> Result<Saved> {
    if !KEYS.iter().any(|(k, _)| *k == key) {
        return Err(Error::UnknownConfig(key.into()));
    }
    let mut saved = load_saved(config_file)?;
    match value {
        Some(value) => saved.insert(key.into(), value.into()),
        None => saved.remove(key),
    };
    if let Some(dir) = config_file.parent() {
        std::fs::create_dir_all(dir).map_err(Error::io(dir))?;
    }
    std::fs::write(config_file, serde_json::to_string_pretty(&saved)?).map_err(Error::io(config_file))?;
    // The database URL can hold a password: keep the file readable by this user only.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(config_file, std::fs::Permissions::from_mode(0o600))
            .map_err(Error::io(config_file))?;
    }
    Ok(saved)
}

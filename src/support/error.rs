use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("HOME is not set")]
    NoHome,
    #[error("invalid meeting id {0:?}")]
    InvalidMeetingId(String),
    #[error("meeting {0} not found")]
    MeetingNotFound(String),
    #[error("meeting {0} is not complete yet")]
    MeetingInProgress(String),
    #[error("{path}: unsupported Hex schema_version {version:?} (afterword understands 1)")]
    UnsupportedSchema { path: PathBuf, version: Option<u64> },
    #[error("unknown generator {0:?}")]
    UnknownGenerator(String),
    #[error("invalid model id {0:?}")]
    InvalidModel(String),
    #[error("a system prompt cannot be empty")]
    EmptyPrompt,
    #[error("unknown setting {0:?}")]
    UnknownConfig(String),
    #[error("unsupported database {0:?}: use a postgres:// or sqlite:// URL")]
    UnsupportedDatabase(String),
    #[error("model failed: {0}")]
    Model(String),
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{path}: {source}")]
    Parse { path: PathBuf, source: serde_json::Error },
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

impl Error {
    pub fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }
}

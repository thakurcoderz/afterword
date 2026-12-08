use serde::{Serialize, Serializer};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Afterword(#[from] afterword::support::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    Io(std::io::Error),
    #[error("{0}")]
    Invalid(String),
    #[error("unknown CLI {0:?}")]
    UnknownCli(String),
    #[error("claude mcp failed: {0}")]
    Claude(String),
}

// Commands must return a Serialize error; the frontend's invoke() rejects with this message string.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

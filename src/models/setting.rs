use serde::Serialize;
use sqlx::PgPool;

use crate::support::{Error, Result};

/// A generator's effective system prompt, as shown on the settings page.
#[derive(Debug, Clone, Serialize)]
pub struct PromptSetting {
    pub generator: &'static str,
    pub prompt: String,
    pub built_in: &'static str,
    pub is_custom: bool,
    /// Whether a run without named generators includes this one.
    pub enabled: bool,
}

/// User preferences that outlive one command, shared by the CLI and (later) the menu-bar app.
pub struct Setting;

impl Setting {
    pub const MODEL: &str = "model";

    /// Suggestions for pickers only: any valid id the claude CLI accepts can be saved.
    pub const KNOWN_MODELS: [&str; 3] = ["claude-haiku-5-5", "claude-sonnet-5-5", "claude-opus-5-5"];

    /// Key for a generator's custom system prompt; absent means the built-in one.
    pub fn prompt_key(generator: &str) -> String {
        format!("prompt.{generator}")
    }

    /// Key for whether a generator runs by default ("true"/"false"); absent means its built-in default.
    pub fn enabled_key(generator: &str) -> String {
        format!("enabled.{generator}")
    }

    pub async fn get(db: &PgPool, key: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT value FROM settings WHERE key = $1")
            .bind(key)
            .fetch_optional(db)
            .await?)
    }

    pub async fn put(db: &PgPool, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO settings (key, value) VALUES ($1, $2)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = now()",
        )
        .bind(key)
        .bind(value)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn forget(db: &PgPool, key: &str) -> Result<()> {
        sqlx::query("DELETE FROM settings WHERE key = $1")
            .bind(key)
            .execute(db)
            .await?;
        Ok(())
    }

    /// The id is passed to `claude --model`, so it must not be able to look like another flag.
    pub fn validate_model(id: &str) -> Result<()> {
        let is_valid = id.starts_with(|c: char| c.is_ascii_alphanumeric())
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'));
        if is_valid {
            Ok(())
        } else {
            Err(Error::InvalidModel(id.into()))
        }
    }
}

use serde::Serialize;
use sqlx::AnyPool;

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

    /// Key for a generator's custom system prompt; absent means the built-in one.
    pub fn prompt_key(generator: &str) -> String {
        format!("prompt.{generator}")
    }

    /// Key for whether a generator runs by default ("true"/"false"); absent means its built-in default.
    pub fn enabled_key(generator: &str) -> String {
        format!("enabled.{generator}")
    }

    pub async fn get(db: &AnyPool, key: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT value FROM settings WHERE key = $1")
            .bind(key)
            .fetch_optional(db)
            .await?)
    }

    pub async fn put(db: &AnyPool, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO settings (key, value) VALUES ($1, $2)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = CURRENT_TIMESTAMP",
        )
        .bind(key)
        .bind(value)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn forget(db: &AnyPool, key: &str) -> Result<()> {
        sqlx::query("DELETE FROM settings WHERE key = $1")
            .bind(key)
            .execute(db)
            .await?;
        Ok(())
    }

    /// The id ends up as a CLI's `--model`, so neither part of `<cli>:<model>` may look like another flag.
    pub fn validate_model(id: &str) -> Result<()> {
        let part_is_valid = |part: &str| {
            part.starts_with(|c: char| c.is_ascii_alphanumeric())
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'))
        };
        // Ollama names carry a tag and maybe a namespace (`library/llama3.2:3b`), so the model part may use `:` and `/`.
        let model_is_valid = |model: &str| part_is_valid(&model.replace([':', '/'], "-"));
        let is_valid = match id.split_once(':') {
            Some((cli, model)) => part_is_valid(cli) && model_is_valid(model),
            None => part_is_valid(id),
        };
        if is_valid {
            Ok(())
        } else {
            Err(Error::InvalidModel(id.into()))
        }
    }
}

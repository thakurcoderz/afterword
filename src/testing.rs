//! Builds the real app with a fake model, for tests.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::Value;
use sqlx::PgPool;

use crate::config::Config;
use crate::services::ModelClient;
use crate::support::Result;
use crate::{App, configure};

/// Answers every prompt with `reply` and remembers which model got which prompt.
pub struct FakeModel {
    pub reply: Value,
    pub prompts: Mutex<Vec<(String, String)>>,
}

impl ModelClient for FakeModel {
    async fn complete(&self, model: &str, _system: &str, user: &str, _schema: &Value) -> Result<Value> {
        self.prompts.lock().unwrap().push((model.into(), user.into()));
        Ok(self.reply.clone())
    }
}

pub fn create(db: PgPool, hex_dir: &Path, output_dir: &Path, reply: Value) -> App<FakeModel> {
    let config = Config {
        hex_dir: hex_dir.into(),
        output_dir: output_dir.into(),
        database_url: String::new(),
        claude_bin: "claude".into(),
        codex_bin: "codex".into(),
        agy_bin: "agy".into(),
        grok_bin: "grok".into(),
        default_model: "claude-haiku-5-5".into(),
        scratch_dir: output_dir.into(),
    };
    configure(
        config,
        db,
        FakeModel {
            reply,
            prompts: Mutex::default(),
        },
    )
}

pub fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

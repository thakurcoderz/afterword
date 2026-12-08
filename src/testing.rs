//! Builds the real app with a fake model, for tests.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::Value;
use sqlx::{AnyPool, ConnectOptions, PgPool};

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

/// On the throwaway Postgres database `sqlx::test` made, reached through the Any driver like the real app.
pub fn create(db: PgPool, hex_dir: &Path, output_dir: &Path, reply: Value) -> App<FakeModel> {
    create_on(any_pool(&db), hex_dir, output_dir, reply)
}

/// The same Postgres test database as an Any pool, connecting lazily so it opens on whichever runtime uses it.
pub fn any_pool(db: &PgPool) -> AnyPool {
    sqlx::any::install_default_drivers();
    AnyPool::connect_lazy(db.connect_options().to_url_lossy().as_str()).expect("test database url")
}

pub fn create_on(db: AnyPool, hex_dir: &Path, output_dir: &Path, reply: Value) -> App<FakeModel> {
    let config = Config {
        hex_dir: hex_dir.into(),
        output_dir: output_dir.into(),
        database_url: String::new(),
        config_file: output_dir.join("config.json"),
        claude_bin: "claude".into(),
        codex_bin: "codex".into(),
        agy_bin: "agy".into(),
        grok_bin: "grok".into(),
        ollama_url: "http://127.0.0.1:11434".into(),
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

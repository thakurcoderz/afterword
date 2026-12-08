use serde::de::DeserializeOwned;
use serde_json::Value;
use std::path::Path;

use afterword::config::Config;
use afterword::services::AgentCli;
use sqlx::PgPool;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;
use tauri::{App, Manager, WebviewWindow, WebviewWindowBuilder};

use crate::AppState;

/// A mock-runtime app wired exactly like production, backed by the given (migrated) test database.
pub struct TestApp {
    pub app: App<MockRuntime>,
    window: WebviewWindow<MockRuntime>,
}

/// `claude_bin` stands in for the claude CLI, so runs never leave the machine in tests.
pub fn create(db: PgPool, output_dir: &Path, claude_bin: &Path) -> TestApp {
    let app = crate::configure(mock_builder())
        .build(mock_context(noop_assets()))
        .expect("failed to build test app");
    let config = Config {
        hex_dir: afterword::testing::fixtures("meetings"),
        output_dir: output_dir.into(),
        database_url: String::new(),
        config_file: output_dir.join("config.json"),
        claude_bin: claude_bin.display().to_string(),
        codex_bin: "codex".into(),
        agy_bin: "agy".into(),
        grok_bin: "grok".into(),
        ollama_url: "http://127.0.0.1:11434".into(),
        default_model: "claude-haiku-5-5".into(),
        scratch_dir: output_dir.into(),
    };
    let model = AgentCli::new(&config);
    // invoke() blocks the test's runtime while commands run on Tauri's; a lazy pool to the same test
    // database opens its connections on Tauri's runtime instead, so they never wait on the blocked one.
    let db = afterword::testing::any_pool(&db);
    app.manage::<AppState>(afterword::configure(config, db, model));
    let window = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("failed to build window");

    TestApp { app, window }
}

impl TestApp {
    /// Invoke a command the way the frontend's `invoke(cmd, args)` does.
    pub fn invoke<T: DeserializeOwned>(&self, cmd: &str, args: Value) -> Result<T, Value> {
        get_ipc_response(
            &self.window,
            InvokeRequest {
                cmd: cmd.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(any(windows, target_os = "android")) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: InvokeBody::Json(args),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
        .map(|body| body.deserialize::<T>().expect("unexpected response shape"))
    }
}

// Prevents an extra console window on Windows in release...
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    // `Afterword.app/Contents/MacOS/afterword-app mcp` is the MCP server, so the app alone is enough to install it.
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        return tauri::async_runtime::block_on(afterword::console::main());
    }
    app_lib::run();
    ExitCode::SUCCESS
}

use tauri::Runtime;
use tauri::ipc::Invoke;

use crate::handlers::{config, generator_runs, mcp, meetings, models, prompts, searches, settings};

pub fn routes<R: Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        meetings::meetings_index,
        meetings::meetings_show,
        searches::searches_index,
        generator_runs::generator_runs_store,
        settings::settings_show,
        config::config_show,
        config::config_update,
        config::app_restart,
        settings::settings_update,
        prompts::prompts_update,
        prompts::prompts_destroy,
        models::models_index,
        mcp::mcp_show,
        mcp::mcp_store,
    ]
}

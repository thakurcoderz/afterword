use afterword::config::Config;
use afterword::services::AgentCli;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Builder, Manager, Runtime, WindowEvent};

use crate::routes;

/// The afterword library app (config, Postgres pool, model client, generators) is the whole state.
pub type AppState = afterword::App<AgentCli>;

pub fn configure<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder.invoke_handler(routes::ipc::routes())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    configure(Builder::default())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state: AppState = tauri::async_runtime::block_on(afterword::connect(Config::from_env()?))?;
            app.manage(state);

            // A menu-bar app: no Dock icon, the tray icon is the way in.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            build_tray(app.handle())?;
            // An accessory app is not activated at launch, so bring the window forward ourselves.
            show_main_window(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing only hides the window; the app keeps living in the menu bar until Quit.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Afterword", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Afterword", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    TrayIconBuilder::with_id("main")
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("Afterword")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

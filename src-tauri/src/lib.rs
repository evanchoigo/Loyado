mod agent_integration;
mod commands;
mod control_api;
mod inspector;
pub mod mcp_server;
mod models;
mod pf_helper;
mod port_manager;
mod process_manager;
mod proxy;
mod shell_env;
mod storage;
mod system_actions;
mod tray;

use control_api::{remove_control_info, write_control_info};
use process_manager::AppState;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState::load();
    let state_for_setup = Arc::clone(&state);
    let state_for_events = Arc::clone(&state);

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::inspect_project,
            commands::upsert_app,
            commands::delete_app,
            commands::start_app,
            commands::stop_app,
            commands::restart_app,
            commands::get_app_logs,
            commands::clear_app_logs,
            commands::update_settings,
            commands::get_port80_status,
            commands::enable_port80,
            commands::disable_port80,
            commands::get_editors,
            commands::get_terminals,
            commands::open_app_browser,
            commands::open_project_finder,
            commands::open_project_terminal,
            commands::open_project_editor,
            commands::get_agent_integrations,
            commands::install_agent,
            commands::uninstall_agent,
            commands::show_main_window_cmd,
            commands::hide_tray_popover_cmd,
            commands::quit_loyado_cmd,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();

            // Store AppHandle for Control API / MCP live synchronization
            let state_handle = Arc::clone(&state_for_setup);
            let h_clone = handle.clone();
            tauri::async_runtime::block_on(async move {
                state_handle.set_app_handle(h_clone).await;
            });

            // Setup native macOS menu bar tray
            tray::setup_tray(&handle, Arc::clone(&state_for_setup))?;

            // Start dual-stack HTTP/WebSocket reverse proxy on configured port (fallback if busy)
            let proxy_state = Arc::clone(&state_for_setup);
            let preferred_port = proxy_state.proxy_bound_port.load(Ordering::Relaxed);
            tauri::async_runtime::spawn(async move {
                let mut bound = None;
                if proxy::start_proxy_servers(Arc::clone(&proxy_state), preferred_port)
                    .await
                    .is_ok()
                {
                    bound = Some(preferred_port);
                } else {
                    for candidate in
                        (preferred_port.saturating_add(1))..(preferred_port.saturating_add(50))
                    {
                        if proxy::start_proxy_servers(Arc::clone(&proxy_state), candidate)
                            .await
                            .is_ok()
                        {
                            bound = Some(candidate);
                            break;
                        }
                    }
                }
                if let Some(port) = bound {
                    let _ = write_control_info(port, &proxy_state.control_token);
                }
            });

            // Hide main window instead of quitting when clicking the red close button
            if let Some(main_win) = app.get_webview_window("main") {
                let win_clone = main_win.clone();
                let st = Arc::clone(&state_for_setup);
                main_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        if !st.is_quitting.load(Ordering::Relaxed) {
                            api.prevent_close();
                            let _ = win_clone.hide();
                        }
                    }
                });
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Loyado application");

    app.run(move |app_handle, event| match event {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            tray::show_main_window(app_handle);
        }
        RunEvent::ExitRequested { .. } => {
            state_for_events.is_quitting.store(true, Ordering::Relaxed);
        }
        RunEvent::Exit => {
            remove_control_info();
            state_for_events.stop_all_blocking();
        }
        _ => {}
    });
}

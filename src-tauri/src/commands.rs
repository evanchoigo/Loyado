use crate::agent_integration::{
    get_agent_integration_summary, install_agent_integration, uninstall_agent_integration,
    AgentIntegrationSummary,
};
use crate::control_api::remove_control_info;
use crate::inspector::inspect_project_dir;
use crate::models::{
    AppConfig, AppInput, AppRuntime, AppSettings, AppSnapshot, DetectedProject, EditorOption,
    LogEntry, Port80Status,
};
use crate::pf_helper::{
    check_port80_status, disable_port80_forwarding, enable_port80_forwarding,
    probe_port80_forwarding,
};
use crate::process_manager::AppState;
use crate::system_actions::{
    list_editors, list_terminals, open_in_editor, open_in_finder, open_in_terminal,
    open_url_in_browser,
};
use crate::tray::{hide_tray_popover, show_main_window};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub async fn get_snapshot(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    let port80 = tokio::task::spawn_blocking(probe_port80_forwarding)
        .await
        .unwrap_or(false);
    Ok(state.snapshot(port80).await)
}

#[tauri::command]
pub async fn inspect_project(dir: String) -> Result<DetectedProject, String> {
    tokio::task::spawn_blocking(move || inspect_project_dir(&dir))
        .await
        .map_err(|e| format!("检查目录任务失败: {e}"))?
}

#[tauri::command]
pub async fn upsert_app(
    app_handle: AppHandle,
    state: State<'_, Arc<AppState>>,
    input: AppInput,
) -> Result<AppConfig, String> {
    state.upsert_app(&app_handle, input).await
}

#[tauri::command]
pub async fn delete_app(
    app_handle: AppHandle,
    state: State<'_, Arc<AppState>>,
    app_id: String,
) -> Result<(), String> {
    state.delete_app(&app_handle, &app_id).await
}

#[tauri::command]
pub async fn start_app(
    app_handle: AppHandle,
    state: State<'_, Arc<AppState>>,
    app_id: String,
) -> Result<AppRuntime, String> {
    state.start_app(&app_handle, &app_id).await
}

#[tauri::command]
pub async fn stop_app(
    app_handle: AppHandle,
    state: State<'_, Arc<AppState>>,
    app_id: String,
) -> Result<AppRuntime, String> {
    state.stop_app(&app_handle, &app_id).await
}

#[tauri::command]
pub async fn restart_app(
    app_handle: AppHandle,
    state: State<'_, Arc<AppState>>,
    app_id: String,
) -> Result<AppRuntime, String> {
    state.restart_app(&app_handle, &app_id).await
}

#[tauri::command]
pub async fn get_app_logs(
    state: State<'_, Arc<AppState>>,
    app_id: String,
) -> Result<Vec<LogEntry>, String> {
    Ok(state.get_logs(&app_id).await)
}

#[tauri::command]
pub async fn clear_app_logs(
    state: State<'_, Arc<AppState>>,
    app_id: String,
) -> Result<(), String> {
    state.clear_logs(&app_id).await;
    Ok(())
}

#[tauri::command]
pub async fn update_settings(
    app_handle: AppHandle,
    state: State<'_, Arc<AppState>>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let saved = state.update_settings(settings).await?;
    let _ = app_handle.emit("settings-changed", &saved);
    Ok(saved)
}

#[tauri::command]
pub async fn get_port80_status(state: State<'_, Arc<AppState>>) -> Result<Port80Status, String> {
    let proxy_port = state.proxy_bound_port.load(Ordering::Relaxed);
    tokio::task::spawn_blocking(move || check_port80_status(proxy_port))
        .await
        .map_err(|e| format!("检查 80 端口状态失败: {e}"))
}

#[tauri::command]
pub async fn enable_port80(state: State<'_, Arc<AppState>>) -> Result<Port80Status, String> {
    let proxy_port = state.proxy_bound_port.load(Ordering::Relaxed);
    tokio::task::spawn_blocking(move || enable_port80_forwarding(proxy_port))
        .await
        .map_err(|e| format!("配置 80 端口任务失败: {e}"))?
}

#[tauri::command]
pub async fn disable_port80(state: State<'_, Arc<AppState>>) -> Result<Port80Status, String> {
    let proxy_port = state.proxy_bound_port.load(Ordering::Relaxed);
    tokio::task::spawn_blocking(move || disable_port80_forwarding(proxy_port))
        .await
        .map_err(|e| format!("卸载 80 端口任务失败: {e}"))?
}

#[tauri::command]
pub async fn get_editors() -> Result<Vec<EditorOption>, String> {
    Ok(list_editors())
}

#[tauri::command]
pub async fn get_terminals() -> Result<Vec<EditorOption>, String> {
    Ok(list_terminals())
}

#[tauri::command]
pub async fn open_app_browser(
    state: State<'_, Arc<AppState>>,
    slug: String,
) -> Result<(), String> {
    let proxy_port = state.proxy_bound_port.load(Ordering::Relaxed);
    let p80 = tokio::task::spawn_blocking(probe_port80_forwarding)
        .await
        .unwrap_or(false);
    let url = if p80 {
        format!("http://{slug}.localhost")
    } else {
        format!("http://{slug}.localhost:{proxy_port}")
    };
    open_url_in_browser(&url)
}

#[tauri::command]
pub async fn open_project_finder(cwd: String) -> Result<(), String> {
    open_in_finder(&cwd)
}

#[tauri::command]
pub async fn open_project_terminal(
    state: State<'_, Arc<AppState>>,
    cwd: String,
) -> Result<(), String> {
    let terminal = state.settings.read().await.preferred_terminal.clone();
    open_in_terminal(&cwd, &terminal)
}

#[tauri::command]
pub async fn open_project_editor(
    state: State<'_, Arc<AppState>>,
    cwd: String,
) -> Result<(), String> {
    let editor = state.settings.read().await.preferred_editor.clone();
    open_in_editor(&cwd, &editor)
}

#[tauri::command]
pub async fn get_agent_integrations() -> Result<AgentIntegrationSummary, String> {
    tokio::task::spawn_blocking(get_agent_integration_summary)
        .await
        .map_err(|e| format!("检查 AI Agent 集成状态失败: {e}"))?
}

#[tauri::command]
pub async fn install_agent(target_id: String) -> Result<AgentIntegrationSummary, String> {
    tokio::task::spawn_blocking(move || install_agent_integration(&target_id))
        .await
        .map_err(|e| format!("安装 AI Agent 集成失败: {e}"))?
}

#[tauri::command]
pub async fn uninstall_agent(target_id: String) -> Result<AgentIntegrationSummary, String> {
    tokio::task::spawn_blocking(move || uninstall_agent_integration(&target_id))
        .await
        .map_err(|e| format!("卸载 AI Agent 集成失败: {e}"))?
}

#[tauri::command]
pub fn show_main_window_cmd(app_handle: AppHandle, app_id: Option<String>) {
    show_main_window(&app_handle);
    if let Some(id) = app_id {
        let _ = app_handle.emit("select-app", id);
    }
}

#[tauri::command]
pub fn hide_tray_popover_cmd(app_handle: AppHandle) {
    hide_tray_popover(&app_handle);
}

#[tauri::command]
pub fn quit_loyado_cmd(app_handle: AppHandle, state: State<'_, Arc<AppState>>) {
    remove_control_info();
    state.stop_all_blocking();
    app_handle.exit(0);
}

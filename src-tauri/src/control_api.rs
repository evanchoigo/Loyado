use crate::inspector::inspect_project_dir;
use crate::models::{normalize_slug, AppConfig, AppInput, AppRuntime, AppStatus, PortMode};
use crate::pf_helper::probe_port80_forwarding;
use crate::port_manager::strip_ansi;
use crate::process_manager::AppState;
use crate::storage::config_file_path;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlInfo {
    pub proxy_port: u16,
    pub token: String,
    pub pid: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartAddRequest {
    pub cwd: String,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub package_manager: Option<crate::models::PackageManager>,
    pub script: Option<String>,
    pub custom_command: Option<String>,
    pub port_mode: Option<PortMode>,
    pub fixed_port: Option<u16>,
    pub extra_args: Option<String>,
    pub env: Option<HashMap<String, String>>,
    #[serde(default = "default_true")]
    pub start: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartUpdateRequest {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub cwd: Option<String>,
    pub package_manager: Option<crate::models::PackageManager>,
    pub script: Option<String>,
    pub custom_command: Option<String>,
    pub port_mode: Option<PortMode>,
    pub fixed_port: Option<u16>,
    pub extra_args: Option<String>,
    pub env: Option<HashMap<String, String>>,
}

pub fn control_file_path() -> Result<PathBuf, String> {
    let cfg = config_file_path()?;
    let dir = cfg
        .parent()
        .ok_or_else(|| "无法定位应用数据目录".to_string())?;
    Ok(dir.join("control.json"))
}

pub fn generate_control_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

pub fn write_control_info(proxy_port: u16, token: &str) -> Result<(), String> {
    let path = control_file_path()?;
    let info = ControlInfo {
        proxy_port,
        token: token.to_string(),
        pid: std::process::id(),
    };
    let json = serde_json::to_string_pretty(&info)
        .map_err(|e| format!("序列化 control.json 失败: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("写入 control.json 失败: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }

    Ok(())
}

pub fn read_control_info() -> Option<ControlInfo> {
    let path = control_file_path().ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn remove_control_info() {
    if let Ok(path) = control_file_path() {
        let _ = fs::remove_file(path);
    }
}

pub fn format_app_url(slug: &str, proxy_port: u16, port80_enabled: bool) -> String {
    if port80_enabled {
        format!("http://{slug}.localhost")
    } else {
        format!("http://{slug}.localhost:{proxy_port}")
    }
}

fn canonicalize_dir(raw: &str) -> String {
    let p = Path::new(raw.trim());
    fs::canonicalize(p)
        .unwrap_or_else(|_| p.to_path_buf())
        .to_string_lossy()
        .to_string()
}

pub fn pick_unique_slug(base: &str, apps: &[AppConfig], ignore_id: Option<&str>) -> String {
    let clean = normalize_slug(base);
    let is_taken = |candidate: &str| {
        apps.iter()
            .any(|a| a.slug.eq_ignore_ascii_case(candidate) && ignore_id != Some(a.id.as_str()))
    };
    if !is_taken(&clean) {
        return clean;
    }
    for n in 2..=999 {
        let candidate = format!("{clean}-{n}");
        if !is_taken(&candidate) {
            return candidate;
        }
    }
    format!("{clean}-{}", &Uuid::new_v4().simple().to_string()[..4])
}

pub fn build_smart_app_input(
    req: SmartAddRequest,
    existing_apps: &[AppConfig],
) -> Result<(AppInput, bool), String> {
    let cwd = canonicalize_dir(&req.cwd);
    if !Path::new(&cwd).is_dir() {
        return Err(format!("项目目录不存在: {}", req.cwd));
    }

    let detected = inspect_project_dir(&cwd)?;

    // If an app for this exact canonical directory already exists, update it smoothly
    let existing = existing_apps
        .iter()
        .find(|a| canonicalize_dir(&a.cwd) == cwd);

    let existing_id = existing.map(|a| a.id.clone());
    let created = existing.is_none();

    let name = req
        .name
        .filter(|s| !s.trim().is_empty())
        .or_else(|| existing.map(|a| a.name.clone()))
        .unwrap_or(detected.name);

    let slug = if let Some(explicit) = req.slug.filter(|s| !s.trim().is_empty()) {
        normalize_slug(&explicit)
    } else if let Some(ex) = existing {
        ex.slug.clone()
    } else {
        pick_unique_slug(&detected.suggested_slug, existing_apps, existing_id.as_deref())
    };

    let package_manager = req
        .package_manager
        .or_else(|| existing.map(|a| a.package_manager.clone()))
        .unwrap_or(detected.package_manager);

    let script = if package_manager == crate::models::PackageManager::Custom {
        None
    } else {
        req.script
            .filter(|s| !s.trim().is_empty())
            .or_else(|| existing.and_then(|a| a.script.clone()))
            .or(detected.recommended_script)
            .or_else(|| Some("dev".to_string()))
    };

    let custom_command = if package_manager == crate::models::PackageManager::Custom {
        req.custom_command
            .or_else(|| existing.and_then(|a| a.custom_command.clone()))
    } else {
        None
    };

    let port_mode = req
        .port_mode
        .or_else(|| existing.map(|a| a.port_mode.clone()))
        .unwrap_or(PortMode::Auto);

    let fixed_port = if port_mode == PortMode::Fixed {
        req.fixed_port
            .or_else(|| existing.and_then(|a| a.fixed_port))
    } else {
        None
    };

    let extra_args = req
        .extra_args
        .or_else(|| existing.map(|a| a.extra_args.clone()))
        .unwrap_or_default();

    let env = req
        .env
        .or_else(|| existing.map(|a| a.env.clone()))
        .unwrap_or_default();

    Ok((
        AppInput {
            id: existing_id,
            name,
            slug,
            cwd,
            package_manager,
            script,
            custom_command,
            framework: detected.framework,
            port_mode,
            fixed_port,
            extra_args,
            env,
        },
        created,
    ))
}

async fn find_app_id(state: &AppState, target: &str) -> Option<String> {
    let apps = state.apps.read().await;
    apps.iter()
        .find(|a| a.id == target || a.slug.eq_ignore_ascii_case(target))
        .map(|a| a.id.clone())
}

async fn wait_for_ready_briefly(state: &AppState, app_id: &str) -> AppRuntime {
    for _ in 0..20 {
        if let Some(rt) = state.runtimes.read().await.get(app_id).cloned() {
            if matches!(rt.status, AppStatus::Running | AppStatus::Error | AppStatus::Stopped) {
                return rt;
            }
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    state
        .runtimes
        .read()
        .await
        .get(app_id)
        .cloned()
        .unwrap_or_else(|| AppRuntime::stopped(app_id.to_string()))
}

fn emit_apps_changed(handle: Option<&AppHandle>) {
    if let Some(h) = handle {
        let _ = h.emit("apps-changed", ());
    }
}

pub async fn handle_control_api(
    method: &str,
    path: &str,
    query: Option<&str>,
    body: &[u8],
    state: Arc<AppState>,
) -> (u16, Value) {
    let proxy_port = state.proxy_bound_port.load(Ordering::Relaxed);
    let port80 = tokio::task::spawn_blocking(probe_port80_forwarding)
        .await
        .unwrap_or(false);

    match (method, path) {
        ("GET", "/__loyado/api/status") => {
            let apps = state.apps.read().await.clone();
            let runtimes = state.runtimes.read().await.clone();
            let items: Vec<Value> = apps
                .iter()
                .map(|app| {
                    let rt = runtimes
                        .get(&app.id)
                        .cloned()
                        .unwrap_or_else(|| AppRuntime::stopped(app.id.clone()));
                    let url = format_app_url(&app.slug, proxy_port, port80);
                    json!({
                        "app": app,
                        "runtime": rt,
                        "url": url,
                    })
                })
                .collect();
            (
                200,
                json!({
                    "ok": true,
                    "proxyPort": proxy_port,
                    "port80Enabled": port80,
                    "apps": items,
                }),
            )
        }

        ("POST", "/__loyado/api/inspect") => {
            #[derive(Deserialize)]
            struct InspectReq {
                cwd: String,
            }
            let Ok(req) = serde_json::from_slice::<InspectReq>(body) else {
                return (400, json!({ "error": "请求体需要包含 cwd 字段" }));
            };
            let cwd = req.cwd;
            match tokio::task::spawn_blocking(move || inspect_project_dir(&cwd)).await {
                Ok(Ok(info)) => (200, json!({ "ok": true, "project": info })),
                Ok(Err(e)) => (400, json!({ "error": e })),
                Err(e) => (500, json!({ "error": format!("检查项目失败: {e}") })),
            }
        }

        ("POST", "/__loyado/api/apps") => {
            let Ok(req) = serde_json::from_slice::<SmartAddRequest>(body) else {
                return (400, json!({ "error": "无效的添加应用请求 JSON" }));
            };
            let should_start = req.start;
            let existing_apps = state.apps.read().await.clone();
            let (input, created) = match build_smart_app_input(req, &existing_apps) {
                Ok(pair) => pair,
                Err(e) => return (400, json!({ "error": e })),
            };

            let app_handle = state.get_app_handle().await;
            let saved = match app_handle.as_ref() {
                Some(h) => state.upsert_app(h, input).await,
                None => state.upsert_app_headless(input).await,
            };

            let saved_app = match saved {
                Ok(a) => a,
                Err(e) => return (400, json!({ "error": e })),
            };

            emit_apps_changed(app_handle.as_ref());

            let runtime = if should_start {
                if let Some(h) = app_handle.as_ref() {
                    if let Err(e) = state.start_app(h, &saved_app.id).await {
                        return (
                            200,
                            json!({
                                "ok": true,
                                "created": created,
                                "app": saved_app,
                                "url": format_app_url(&saved_app.slug, proxy_port, port80),
                                "startError": e,
                            }),
                        );
                    }
                    wait_for_ready_briefly(&state, &saved_app.id).await
                } else {
                    AppRuntime::stopped(saved_app.id.clone())
                }
            } else {
                state
                    .runtimes
                    .read()
                    .await
                    .get(&saved_app.id)
                    .cloned()
                    .unwrap_or_else(|| AppRuntime::stopped(saved_app.id.clone()))
            };

            (
                200,
                json!({
                    "ok": true,
                    "created": created,
                    "app": saved_app,
                    "runtime": runtime,
                    "url": format_app_url(&saved_app.slug, proxy_port, port80),
                }),
            )
        }

        _ if path.starts_with("/__loyado/api/apps/") => {
            let rest = &path["/__loyado/api/apps/".len()..];
            let mut parts = rest.split('/');
            let target = parts.next().unwrap_or("");
            let action = parts.next();

            if target.is_empty() {
                return (400, json!({ "error": "缺少应用 id 或 slug" }));
            }

            let Some(app_id) = find_app_id(&state, target).await else {
                return (404, json!({ "error": format!("未找到应用: {target}") }));
            };
            let app_handle = state.get_app_handle().await;

            match (method, action) {
                ("PUT", None) => {
                    let Ok(req) = serde_json::from_slice::<SmartUpdateRequest>(body) else {
                        return (400, json!({ "error": "无效的更新请求 JSON" }));
                    };
                    let current = {
                        let apps = state.apps.read().await;
                        apps.iter().find(|a| a.id == app_id).cloned()
                    };
                    let Some(curr) = current else {
                        return (404, json!({ "error": "应用不存在" }));
                    };
                    let input = AppInput {
                        id: Some(curr.id),
                        name: req.name.unwrap_or(curr.name),
                        slug: req.slug.unwrap_or(curr.slug),
                        cwd: req.cwd.unwrap_or(curr.cwd),
                        package_manager: req.package_manager.unwrap_or(curr.package_manager),
                        script: req.script.or(curr.script),
                        custom_command: req.custom_command.or(curr.custom_command),
                        framework: curr.framework,
                        port_mode: req.port_mode.unwrap_or(curr.port_mode),
                        fixed_port: req.fixed_port.or(curr.fixed_port),
                        extra_args: req.extra_args.unwrap_or(curr.extra_args),
                        env: req.env.unwrap_or(curr.env),
                    };
                    let res = match app_handle.as_ref() {
                        Some(h) => state.upsert_app(h, input).await,
                        None => state.upsert_app_headless(input).await,
                    };
                    match res {
                        Ok(saved) => {
                            emit_apps_changed(app_handle.as_ref());
                            (
                                200,
                                json!({
                                    "ok": true,
                                    "app": saved,
                                    "url": format_app_url(&saved.slug, proxy_port, port80),
                                }),
                            )
                        }
                        Err(e) => (400, json!({ "error": e })),
                    }
                }

                ("DELETE", None) => {
                    let res = match app_handle.as_ref() {
                        Some(h) => state.delete_app(h, &app_id).await,
                        None => state.delete_app_headless(&app_id).await,
                    };
                    match res {
                        Ok(()) => {
                            emit_apps_changed(app_handle.as_ref());
                            (200, json!({ "ok": true, "removed": target }))
                        }
                        Err(e) => (400, json!({ "error": e })),
                    }
                }

                ("POST", Some("start")) => {
                    let Some(h) = app_handle.as_ref() else {
                        return (503, json!({ "error": "Loyado 桌面端未就绪" }));
                    };
                    if let Err(e) = state.start_app(h, &app_id).await {
                        return (400, json!({ "error": e }));
                    }
                    let rt = wait_for_ready_briefly(&state, &app_id).await;
                    let app = state
                        .apps
                        .read()
                        .await
                        .iter()
                        .find(|a| a.id == app_id)
                        .cloned();
                    let url = app
                        .as_ref()
                        .map(|a| format_app_url(&a.slug, proxy_port, port80));
                    (200, json!({ "ok": true, "app": app, "runtime": rt, "url": url }))
                }

                ("POST", Some("stop")) => {
                    let Some(h) = app_handle.as_ref() else {
                        return (503, json!({ "error": "Loyado 桌面端未就绪" }));
                    };
                    match state.stop_app(h, &app_id).await {
                        Ok(rt) => (200, json!({ "ok": true, "runtime": rt })),
                        Err(e) => (400, json!({ "error": e })),
                    }
                }

                ("POST", Some("restart")) => {
                    let Some(h) = app_handle.as_ref() else {
                        return (503, json!({ "error": "Loyado 桌面端未就绪" }));
                    };
                    if let Err(e) = state.restart_app(h, &app_id).await {
                        return (400, json!({ "error": e }));
                    }
                    let rt = wait_for_ready_briefly(&state, &app_id).await;
                    let app = state
                        .apps
                        .read()
                        .await
                        .iter()
                        .find(|a| a.id == app_id)
                        .cloned();
                    let url = app
                        .as_ref()
                        .map(|a| format_app_url(&a.slug, proxy_port, port80));
                    (200, json!({ "ok": true, "app": app, "runtime": rt, "url": url }))
                }

                ("GET", Some("logs")) => {
                    let tail: usize = query
                        .and_then(|q| {
                            q.split('&')
                                .find_map(|kv| kv.strip_prefix("tail="))
                                .and_then(|v| v.parse().ok())
                        })
                        .unwrap_or(80)
                        .clamp(1, 500);

                    let all = state.get_logs(&app_id).await;
                    let start_idx = all.len().saturating_sub(tail);
                    let lines: Vec<Value> = all[start_idx..]
                        .iter()
                        .map(|entry| {
                            json!({
                                "timestamp": entry.timestamp,
                                "stream": entry.stream,
                                "text": strip_ansi(&entry.text),
                            })
                        })
                        .collect();
                    (200, json!({ "ok": true, "total": all.len(), "lines": lines }))
                }

                _ => (404, json!({ "error": "未知的 Control API 操作" })),
            }
        }

        _ => (404, json!({ "error": "未知的 Control API 路径" })),
    }
}

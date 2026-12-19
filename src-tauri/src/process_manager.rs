use crate::control_api::generate_control_token;
use crate::models::{
    normalize_slug, validate_slug, AppConfig, AppInput, AppRuntime, AppSettings, AppSnapshot,
    AppStatus, LogEntry, PortMode, StoredData,
};
use crate::port_manager::{
    allocate_free_port, build_launch_command, detect_listening_port_for_pgid,
    extract_port_from_log_line, is_port_accepting,
};
use crate::shell_env::{build_project_env, resolve_executable};
use crate::storage::{load_stored_data, save_stored_data};
use crate::tray::refresh_tray_menu;
use chrono::Utc;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{Mutex, RwLock};
use uuid::Uuid;

const MAX_LOG_LINES_PER_APP: usize = 2000;

struct ManagedChild {
    pgid: u32,
    stopping: Arc<AtomicBool>,
}

pub struct AppState {
    pub apps: RwLock<Vec<AppConfig>>,
    pub settings: RwLock<AppSettings>,
    pub runtimes: RwLock<HashMap<String, AppRuntime>>,
    pub logs: RwLock<HashMap<String, VecDeque<LogEntry>>>,
    children: Mutex<HashMap<String, ManagedChild>>,
    pub proxy_bound_port: AtomicU16,
    pub control_token: String,
    app_handle: RwLock<Option<AppHandle>>,
    next_log_id: AtomicU64,
    pub is_quitting: AtomicBool,
}

impl AppState {
    pub fn load() -> Arc<Self> {
        let stored = load_stored_data();
        let mut runtimes = HashMap::new();
        for app in &stored.apps {
            runtimes.insert(app.id.clone(), AppRuntime::stopped(app.id.clone()));
        }
        let proxy_port = stored.settings.proxy_port;
        Arc::new(Self {
            apps: RwLock::new(stored.apps),
            settings: RwLock::new(stored.settings),
            runtimes: RwLock::new(runtimes),
            logs: RwLock::new(HashMap::new()),
            children: Mutex::new(HashMap::new()),
            proxy_bound_port: AtomicU16::new(proxy_port),
            control_token: generate_control_token(),
            app_handle: RwLock::new(None),
            next_log_id: AtomicU64::new(1),
            is_quitting: AtomicBool::new(false),
        })
    }

    pub async fn set_app_handle(&self, handle: AppHandle) {
        *self.app_handle.write().await = Some(handle);
    }

    pub async fn get_app_handle(&self) -> Option<AppHandle> {
        self.app_handle.read().await.clone()
    }

    async fn persist(&self) -> Result<(), String> {
        let data = StoredData {
            apps: self.apps.read().await.clone(),
            settings: self.settings.read().await.clone(),
        };
        save_stored_data(&data)
    }

    pub async fn snapshot(&self, port80_enabled: bool) -> AppSnapshot {
        AppSnapshot {
            apps: self.apps.read().await.clone(),
            runtimes: self.runtimes.read().await.clone(),
            settings: self.settings.read().await.clone(),
            proxy_bound_port: self.proxy_bound_port.load(Ordering::Relaxed),
            port80_enabled,
        }
    }

    pub async fn get_logs(&self, app_id: &str) -> Vec<LogEntry> {
        self.logs
            .read()
            .await
            .get(app_id)
            .map(|q| q.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub async fn clear_logs(&self, app_id: &str) {
        if let Some(q) = self.logs.write().await.get_mut(app_id) {
            q.clear();
        }
    }

    pub async fn push_log(
        &self,
        app_handle: Option<&AppHandle>,
        app_id: &str,
        stream: &str,
        text: String,
    ) {
        let entry = LogEntry {
            id: self.next_log_id.fetch_add(1, Ordering::Relaxed),
            app_id: app_id.to_string(),
            timestamp: Utc::now().timestamp_millis(),
            stream: stream.to_string(),
            text,
        };
        {
            let mut logs_map = self.logs.write().await;
            let queue = logs_map
                .entry(app_id.to_string())
                .or_insert_with(|| VecDeque::with_capacity(256));
            if queue.len() >= MAX_LOG_LINES_PER_APP {
                queue.pop_front();
            }
            queue.push_back(entry.clone());
        }
        if let Some(handle) = app_handle {
            let _ = handle.emit("app-log", &entry);
        }
    }

    async fn emit_runtime(&self, app_handle: &AppHandle, runtime: &AppRuntime) {
        let _ = app_handle.emit("app-runtime-changed", runtime);
        refresh_tray_menu(app_handle, self).await;
    }

    pub async fn upsert_app(
        &self,
        app_handle: &AppHandle,
        input: AppInput,
    ) -> Result<AppConfig, String> {
        let saved = self.upsert_app_headless(input).await?;
        refresh_tray_menu(app_handle, self).await;
        Ok(saved)
    }

    pub async fn upsert_app_headless(&self, input: AppInput) -> Result<AppConfig, String> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err("应用名称不能为空".to_string());
        }
        let slug = normalize_slug(&input.slug);
        validate_slug(&slug)?;

        let cwd = input.cwd.trim().to_string();
        if cwd.is_empty() || !Path::new(&cwd).is_dir() {
            return Err("项目目录不存在，请选择有效文件夹".to_string());
        }

        if input.port_mode == PortMode::Fixed {
            match input.fixed_port {
                Some(p) if p >= 1024 => {}
                _ => return Err("固定端口模式下请填写 1024 ~ 65535 之间的端口号".to_string()),
            }
        }

        let now = Utc::now().timestamp_millis();
        let mut apps = self.apps.write().await;

        // Ensure subdomain slug uniqueness
        if let Some(conflict) = apps
            .iter()
            .find(|a| a.slug == slug && input.id.as_deref() != Some(a.id.as_str()))
        {
            return Err(format!(
                "路由名 {}.localhost 已被「{}」占用",
                slug, conflict.name
            ));
        }

        let saved = if let Some(ref existing_id) = input.id {
            let existing = apps
                .iter_mut()
                .find(|a| a.id == *existing_id)
                .ok_or_else(|| "未找到需要编辑的应用".to_string())?;
            existing.name = name;
            existing.slug = slug;
            existing.cwd = cwd;
            existing.package_manager = input.package_manager;
            existing.script = input.script;
            existing.custom_command = input.custom_command;
            existing.framework = input.framework;
            existing.port_mode = input.port_mode;
            existing.fixed_port = input.fixed_port;
            existing.extra_args = input.extra_args;
            existing.env = input.env;
            existing.updated_at = now;
            existing.clone()
        } else {
            let cfg = AppConfig {
                id: Uuid::new_v4().to_string(),
                name,
                slug,
                cwd,
                package_manager: input.package_manager,
                script: input.script,
                custom_command: input.custom_command,
                framework: input.framework,
                port_mode: input.port_mode,
                fixed_port: input.fixed_port,
                extra_args: input.extra_args,
                env: input.env,
                created_at: now,
                updated_at: now,
            };
            apps.push(cfg.clone());
            self.runtimes
                .write()
                .await
                .insert(cfg.id.clone(), AppRuntime::stopped(cfg.id.clone()));
            cfg
        };

        drop(apps);
        self.persist().await?;
        Ok(saved)
    }

    pub async fn delete_app(
        self: &Arc<Self>,
        app_handle: &AppHandle,
        app_id: &str,
    ) -> Result<(), String> {
        let _ = self.stop_app(app_handle, app_id).await;
        self.delete_app_headless(app_id).await?;
        refresh_tray_menu(app_handle, self).await;
        Ok(())
    }

    pub async fn delete_app_headless(&self, app_id: &str) -> Result<(), String> {
        {
            let mut apps = self.apps.write().await;
            apps.retain(|a| a.id != app_id);
        }
        self.runtimes.write().await.remove(app_id);
        self.logs.write().await.remove(app_id);
        self.persist().await?;
        Ok(())
    }

    pub async fn update_settings(&self, new_settings: AppSettings) -> Result<AppSettings, String> {
        if new_settings.proxy_port < 1024 {
            return Err("代理端口需在 1024 ~ 65535 之间".to_string());
        }
        {
            let mut s = self.settings.write().await;
            *s = new_settings.clone();
        }
        self.persist().await?;
        Ok(new_settings)
    }

    pub async fn find_route_target(&self, slug: &str) -> RouteLookup {
        let apps = self.apps.read().await;
        let Some(app) = apps.iter().find(|a| a.slug.eq_ignore_ascii_case(slug)) else {
            return RouteLookup::NotFound;
        };
        let app_clone = app.clone();
        drop(apps);

        let runtimes = self.runtimes.read().await;
        let runtime = runtimes
            .get(&app_clone.id)
            .cloned()
            .unwrap_or_else(|| AppRuntime::stopped(app_clone.id.clone()));

        if matches!(runtime.status, AppStatus::Running | AppStatus::Starting) {
            if let Some(port) = runtime.active_port.or(runtime.assigned_port) {
                return RouteLookup::Running {
                    app: app_clone,
                    port,
                    starting: runtime.status == AppStatus::Starting,
                };
            }
        }

        RouteLookup::Inactive {
            app: app_clone,
            runtime,
        }
    }

    pub async fn start_app(
        self: &Arc<Self>,
        app_handle: &AppHandle,
        app_id: &str,
    ) -> Result<AppRuntime, String> {
        let app = {
            let apps = self.apps.read().await;
            apps.iter()
                .find(|a| a.id == app_id)
                .cloned()
                .ok_or_else(|| "未找到该应用".to_string())?
        };

        if self.children.lock().await.contains_key(app_id) {
            let rt = self
                .runtimes
                .read()
                .await
                .get(app_id)
                .cloned()
                .unwrap_or_else(|| AppRuntime::stopped(app_id.to_string()));
            return Ok(rt);
        }

        if !Path::new(&app.cwd).is_dir() {
            return Err(format!("项目目录不存在: {}", app.cwd));
        }

        // Collect currently reserved ports
        let reserved: HashSet<u16> = {
            let rts = self.runtimes.read().await;
            rts.values()
                .filter(|r| matches!(r.status, AppStatus::Running | AppStatus::Starting))
                .flat_map(|r| [r.assigned_port, r.active_port].into_iter().flatten())
                .collect()
        };

        let proxy_port = self.proxy_bound_port.load(Ordering::Relaxed);
        let assigned_port = match app.port_mode {
            PortMode::Fixed => app
                .fixed_port
                .ok_or_else(|| "未配置固定端口号".to_string())?,
            PortMode::Auto => allocate_free_port(&reserved, proxy_port)?,
        };

        let launch = build_launch_command(&app, assigned_port);
        let mut env_map = build_project_env(Path::new(&app.cwd), &app.env);
        env_map.insert("PORT".to_string(), assigned_port.to_string());
        let resolved_program = resolve_executable(&launch.program, &mut env_map);

        self.push_log(
            Some(app_handle),
            app_id,
            "system",
            format!(
                "▸ 启动命令: {}  (目录: {}, 分配端口: {})",
                launch.display, app.cwd, assigned_port
            ),
        )
        .await;

        let mut cmd = Command::new(&resolved_program);
        cmd.args(&launch.args)
            .current_dir(&app.cwd)
            .env_clear()
            .envs(&env_map)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(false);

        // Place child in its own Unix process group so stop kills the entire subtree
        unsafe {
            cmd.pre_exec(|| {
                libc::setpgid(0, 0);
                Ok(())
            });
        }

        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!(
                    "未找到命令「{}」，请确认已安装且位于 PATH 中（当前 PATH: {}）",
                    launch.program,
                    env_map.get("PATH").map(String::as_str).unwrap_or("")
                )
            } else {
                format!("启动进程失败 ({}): {}", launch.program, e)
            }
        })?;

        let pid = child
            .id()
            .ok_or_else(|| "进程启动后未能获取 PID".to_string())?;
        let pgid = pid;
        let stopping = Arc::new(AtomicBool::new(false));

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let initial_runtime = AppRuntime {
            app_id: app_id.to_string(),
            status: AppStatus::Starting,
            pid: Some(pid),
            assigned_port: Some(assigned_port),
            detected_port: None,
            active_port: if app.port_mode == PortMode::Fixed {
                Some(assigned_port)
            } else {
                None
            },
            started_at: Some(Utc::now().timestamp_millis()),
            exit_code: None,
            last_error: None,
        };

        {
            self.runtimes
                .write()
                .await
                .insert(app_id.to_string(), initial_runtime.clone());
            self.children.lock().await.insert(
                app_id.to_string(),
                ManagedChild {
                    pgid,
                    stopping: stopping.clone(),
                },
            );
        }

        self.emit_runtime(app_handle, &initial_runtime).await;

        // Spawn stdout reader
        if let Some(out) = stdout {
            let state = Arc::clone(self);
            let handle = app_handle.clone();
            let id = app_id.to_string();
            let fixed_port = if app.port_mode == PortMode::Fixed {
                app.fixed_port
            } else {
                None
            };
            tokio::spawn(async move {
                let mut reader = BufReader::new(out).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    if let Some(found_port) = extract_port_from_log_line(&line, proxy_port) {
                        state
                            .record_detected_port(&handle, &id, found_port, fixed_port)
                            .await;
                    }
                    state.push_log(Some(&handle), &id, "stdout", line).await;
                }
            });
        }

        // Spawn stderr reader
        if let Some(err) = stderr {
            let state = Arc::clone(self);
            let handle = app_handle.clone();
            let id = app_id.to_string();
            let fixed_port = if app.port_mode == PortMode::Fixed {
                app.fixed_port
            } else {
                None
            };
            tokio::spawn(async move {
                let mut reader = BufReader::new(err).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    if let Some(found_port) = extract_port_from_log_line(&line, proxy_port) {
                        state
                            .record_detected_port(&handle, &id, found_port, fixed_port)
                            .await;
                    }
                    state.push_log(Some(&handle), &id, "stderr", line).await;
                }
            });
        }

        // Spawn port probe task (handles apps that don't print URL or override port)
        {
            let state = Arc::clone(self);
            let handle = app_handle.clone();
            let id = app_id.to_string();
            let stop_flag = stopping.clone();
            let fixed_port = if app.port_mode == PortMode::Fixed {
                app.fixed_port
            } else {
                None
            };
            tokio::spawn(async move {
                for tick in 0..120u32 {
                    tokio::time::sleep(Duration::from_millis(if tick < 20 { 400 } else { 1500 }))
                        .await;
                    if stop_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    let current = state.runtimes.read().await.get(&id).cloned();
                    let Some(rt) = current else {
                        break;
                    };
                    if rt.pid != Some(pid)
                        || matches!(rt.status, AppStatus::Stopped | AppStatus::Error)
                    {
                        break;
                    }

                    // 1) Check if assigned port is already accepting connections
                    let check_port = fixed_port.unwrap_or(assigned_port);
                    let assigned_live =
                        tokio::task::spawn_blocking(move || is_port_accepting(check_port))
                            .await
                            .unwrap_or(false);
                    if assigned_live {
                        state
                            .mark_running_on_port(&handle, &id, check_port, false)
                            .await;
                        // Still do occasional lsof check if starting? No, port is live!
                        if tick >= 10 {
                            break;
                        }
                        continue;
                    }

                    // 2) Fallback: probe process group via lsof
                    let found = tokio::task::spawn_blocking(move || {
                        detect_listening_port_for_pgid(pgid, proxy_port)
                    })
                    .await
                    .unwrap_or(None);

                    if let Some(real_port) = found {
                        state
                            .record_detected_port(&handle, &id, real_port, fixed_port)
                            .await;
                        state
                            .mark_running_on_port(&handle, &id, real_port, true)
                            .await;
                        break;
                    }
                }
            });
        }

        // Spawn child exit watcher
        {
            let state = Arc::clone(self);
            let handle = app_handle.clone();
            let id = app_id.to_string();
            let stop_flag = stopping.clone();
            tokio::spawn(async move {
                let status = child.wait().await;
                let was_stopping = stop_flag.load(Ordering::Relaxed);
                state.children.lock().await.remove(&id);

                let (final_status, code, err_msg) = match status {
                    Ok(exit) => {
                        let c = exit.code();
                        if was_stopping || exit.success() {
                            (AppStatus::Stopped, c, None)
                        } else {
                            (
                                AppStatus::Error,
                                c,
                                Some(format!("进程异常退出 (exit code: {:?})", c)),
                            )
                        }
                    }
                    Err(e) => (
                        AppStatus::Error,
                        None,
                        Some(format!("等待进程退出失败: {e}")),
                    ),
                };

                let new_rt = AppRuntime {
                    app_id: id.clone(),
                    status: final_status.clone(),
                    pid: None,
                    assigned_port: None,
                    detected_port: None,
                    active_port: None,
                    started_at: None,
                    exit_code: code,
                    last_error: err_msg.clone(),
                };

                state.runtimes.write().await.insert(id.clone(), new_rt.clone());
                let log_msg = if was_stopping {
                    "■ 服务已停止".to_string()
                } else if let Some(err) = err_msg {
                    format!("✕ {}", err)
                } else {
                    "■ 进程已正常结束".to_string()
                };
                state.push_log(Some(&handle), &id, "system", log_msg).await;
                state.emit_runtime(&handle, &new_rt).await;
            });
        }

        Ok(initial_runtime)
    }

    async fn record_detected_port(
        &self,
        app_handle: &AppHandle,
        app_id: &str,
        detected: u16,
        fixed_port: Option<u16>,
    ) {
        let updated = {
            let mut rts = self.runtimes.write().await;
            let Some(rt) = rts.get_mut(app_id) else {
                return;
            };
            if matches!(rt.status, AppStatus::Stopped | AppStatus::Error) {
                return;
            }
            let target = fixed_port.unwrap_or(detected);
            let changed = rt.detected_port != Some(detected)
                || rt.active_port != Some(target)
                || rt.status != AppStatus::Running;
            rt.detected_port = Some(detected);
            rt.active_port = Some(target);
            rt.status = AppStatus::Running;
            if changed {
                Some(rt.clone())
            } else {
                None
            }
        };

        if let Some(rt) = updated {
            self.emit_runtime(app_handle, &rt).await;
        }
    }

    async fn mark_running_on_port(
        &self,
        app_handle: &AppHandle,
        app_id: &str,
        port: u16,
        from_detection: bool,
    ) {
        let updated = {
            let mut rts = self.runtimes.write().await;
            let Some(rt) = rts.get_mut(app_id) else {
                return;
            };
            if matches!(rt.status, AppStatus::Stopped | AppStatus::Error) {
                return;
            }
            let changed = rt.status != AppStatus::Running || rt.active_port != Some(port);
            rt.status = AppStatus::Running;
            rt.active_port = Some(port);
            if from_detection {
                rt.detected_port = Some(port);
            }
            if changed {
                Some(rt.clone())
            } else {
                None
            }
        };

        if let Some(rt) = updated {
            self.emit_runtime(app_handle, &rt).await;
        }
    }

    pub async fn stop_app(
        &self,
        app_handle: &AppHandle,
        app_id: &str,
    ) -> Result<AppRuntime, String> {
        let child_info = {
            let children = self.children.lock().await;
            children
                .get(app_id)
                .map(|c| (c.pgid, c.stopping.clone()))
        };

        if let Some((pgid, stop_flag)) = child_info {
            stop_flag.store(true, Ordering::Relaxed);
            self.push_log(Some(app_handle), app_id, "system", "▸ 正在停止服务...".to_string())
                .await;

            // Graceful SIGTERM to entire process group
            unsafe {
                libc::kill(-(pgid as i32), libc::SIGTERM);
            }

            // Wait up to 3.5s for clean exit
            for _ in 0..35 {
                tokio::time::sleep(Duration::from_millis(100)).await;
                if !self.children.lock().await.contains_key(app_id) {
                    break;
                }
            }

            // Force SIGKILL if still alive
            if self.children.lock().await.contains_key(app_id) {
                unsafe {
                    libc::kill(-(pgid as i32), libc::SIGKILL);
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }

        let stopped = AppRuntime::stopped(app_id.to_string());
        self.runtimes
            .write()
            .await
            .insert(app_id.to_string(), stopped.clone());
        self.emit_runtime(app_handle, &stopped).await;
        Ok(stopped)
    }

    pub async fn restart_app(
        self: &Arc<Self>,
        app_handle: &AppHandle,
        app_id: &str,
    ) -> Result<AppRuntime, String> {
        self.stop_app(app_handle, app_id).await?;
        tokio::time::sleep(Duration::from_millis(200)).await;
        self.start_app(app_handle, app_id).await
    }

    /// Synchronously terminate all running process groups during app quit.
    pub fn stop_all_blocking(&self) {
        self.is_quitting.store(true, Ordering::Relaxed);
        let pgids: Vec<u32> = if let Ok(children) = self.children.try_lock() {
            children
                .values()
                .map(|c| {
                    c.stopping.store(true, Ordering::Relaxed);
                    c.pgid
                })
                .collect()
        } else {
            Vec::new()
        };

        if pgids.is_empty() {
            return;
        }

        for pgid in &pgids {
            unsafe {
                libc::kill(-(*pgid as i32), libc::SIGTERM);
            }
        }

        std::thread::sleep(Duration::from_millis(600));

        for pgid in &pgids {
            unsafe {
                // Check if process group still exists
                if libc::kill(-(*pgid as i32), 0) == 0 {
                    libc::kill(-(*pgid as i32), libc::SIGKILL);
                }
            }
        }
    }
}

pub enum RouteLookup {
    Running {
        app: AppConfig,
        port: u16,
        starting: bool,
    },
    Inactive {
        app: AppConfig,
        runtime: AppRuntime,
    },
    NotFound,
}

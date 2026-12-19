use crate::control_api::{
    build_smart_app_input, format_app_url, read_control_info, ControlInfo, SmartAddRequest,
};
use crate::inspector::inspect_project_dir;
use crate::models::{normalize_slug, validate_slug, AppConfig, PackageManager, PortMode};
use crate::pf_helper::probe_port80_forwarding;
use crate::storage::{load_stored_data, save_stored_data};
use bytes::Bytes;
use chrono::Utc;
use http_body_util::{BodyExt, Full};
use hyper::header::{CONTENT_TYPE, HOST};
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use uuid::Uuid;

const SERVER_NAME: &str = "loyado";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

async fn call_control_api(
    info: &ControlInfo,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> Result<(u16, Value), String> {
    let stream = TcpStream::connect(("127.0.0.1", info.proxy_port))
        .await
        .map_err(|e| format!("无法连接 Loyado 控制服务: {e}"))?;
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake(io)
        .await
        .map_err(|e| format!("控制服务握手失败: {e}"))?;
    tokio::spawn(async move {
        let _ = conn.await;
    });

    let body_bytes = match body {
        Some(v) => Bytes::from(v.to_string()),
        None => Bytes::new(),
    };

    let req = Request::builder()
        .method(method)
        .uri(path)
        .header(HOST, format!("127.0.0.1:{}", info.proxy_port))
        .header("x-loyado-token", &info.token)
        .header(CONTENT_TYPE, "application/json")
        .body(Full::new(body_bytes))
        .map_err(|e| format!("构造控制请求失败: {e}"))?;

    let resp = sender
        .send_request(req)
        .await
        .map_err(|e| format!("发送控制请求失败: {e}"))?;
    let status = resp.status().as_u16();
    let bytes = resp
        .into_body()
        .collect()
        .await
        .map_err(|e| format!("读取控制响应失败: {e}"))?
        .to_bytes();
    let parsed: Value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes).to_string() }));
    Ok((status, parsed))
}

async fn get_live_control_info() -> Option<ControlInfo> {
    let info = read_control_info()?;
    match call_control_api(&info, Method::GET, "/__loyado/api/status", None).await {
        Ok((200, _)) => Some(info),
        _ => None,
    }
}

fn find_loyado_app_bundle() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            if ancestor
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("app"))
                .unwrap_or(false)
            {
                return Some(ancestor.to_path_buf());
            }
        }
    }
    let system_app = PathBuf::from("/Applications/Loyado.app");
    if system_app.exists() {
        return Some(system_app);
    }
    None
}

async fn ensure_live_control() -> Result<ControlInfo, String> {
    if let Some(info) = get_live_control_info().await {
        return Ok(info);
    }

    // Attempt to launch Loyado desktop app in the background so services can run
    if let Some(bundle) = find_loyado_app_bundle() {
        let _ = Command::new("open").args(["-g", "-a"]).arg(&bundle).spawn();
        for _ in 0..24 {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if let Some(info) = get_live_control_info().await {
                return Ok(info);
            }
        }
    }

    Err("Loyado 桌面端未运行，请先启动 Loyado 应用后重试".to_string())
}

fn offline_list_apps() -> Value {
    let stored = load_stored_data();
    let proxy_port = stored.settings.proxy_port;
    let port80 = probe_port80_forwarding();
    let items: Vec<Value> = stored
        .apps
        .iter()
        .map(|app| {
            json!({
                "app": app,
                "runtime": {
                    "appId": app.id,
                    "status": "stopped"
                },
                "url": format_app_url(&app.slug, proxy_port, port80),
            })
        })
        .collect();
    json!({
        "ok": true,
        "loyadoRunning": false,
        "proxyPort": proxy_port,
        "port80Enabled": port80,
        "apps": items,
    })
}

fn offline_add_app(req: SmartAddRequest) -> Result<Value, String> {
    let mut stored = load_stored_data();
    let (input, created) = build_smart_app_input(req, &stored.apps)?;
    let slug = normalize_slug(&input.slug);
    validate_slug(&slug)?;

    if let Some(conflict) = stored
        .apps
        .iter()
        .find(|a| a.slug == slug && input.id.as_deref() != Some(a.id.as_str()))
    {
        return Err(format!(
            "路由名 {}.localhost 已被「{}」占用",
            slug, conflict.name
        ));
    }

    let now = Utc::now().timestamp_millis();
    let saved = if let Some(ref existing_id) = input.id {
        let existing = stored
            .apps
            .iter_mut()
            .find(|a| a.id == *existing_id)
            .ok_or_else(|| "未找到需要编辑的应用".to_string())?;
        existing.name = input.name;
        existing.slug = slug;
        existing.cwd = input.cwd;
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
            name: input.name,
            slug,
            cwd: input.cwd,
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
        stored.apps.push(cfg.clone());
        cfg
    };

    let proxy_port = stored.settings.proxy_port;
    save_stored_data(&stored)?;
    let port80 = probe_port80_forwarding();
    Ok(json!({
        "ok": true,
        "loyadoRunning": false,
        "created": created,
        "app": saved,
        "url": format_app_url(&saved.slug, proxy_port, port80),
        "note": "应用配置已保存；启动 Loyado 桌面应用后即可直接运行并访问该域名。"
    }))
}

fn offline_remove_app(target: &str) -> Result<Value, String> {
    let mut stored = load_stored_data();
    let before = stored.apps.len();
    stored
        .apps
        .retain(|a| a.id != target && !a.slug.eq_ignore_ascii_case(target));
    if stored.apps.len() == before {
        return Err(format!("未找到应用: {target}"));
    }
    save_stored_data(&stored)?;
    Ok(json!({ "ok": true, "removed": target }))
}

fn parse_pm(s: &str) -> Option<PackageManager> {
    match s.trim().to_lowercase().as_str() {
        "pnpm" => Some(PackageManager::Pnpm),
        "npm" => Some(PackageManager::Npm),
        "yarn" => Some(PackageManager::Yarn),
        "bun" => Some(PackageManager::Bun),
        "custom" => Some(PackageManager::Custom),
        _ => None,
    }
}

fn parse_port_mode(s: &str) -> Option<PortMode> {
    match s.trim().to_lowercase().as_str() {
        "auto" => Some(PortMode::Auto),
        "fixed" => Some(PortMode::Fixed),
        _ => None,
    }
}

pub fn mcp_tools_schema() -> Value {
    json!([
        {
            "name": "loyado_list_apps",
            "description": "List all local web apps managed by Loyado, including their running status, *.localhost URL, active internal port, framework, and directory.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "loyado_inspect_project",
            "description": "Inspect a local directory to preview its package.json scripts, detected framework (Vite/Next.js/Nuxt/Express/etc.), package manager (pnpm/bun/yarn/npm), and suggested *.localhost subdomain.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "cwd": {
                        "type": "string",
                        "description": "Absolute path to the local web project directory."
                    }
                },
                "required": ["cwd"]
            }
        },
        {
            "name": "loyado_add_app",
            "description": "Zero-config add (or update if same directory already exists) a local web project into Loyado and optionally start it immediately. Only `cwd` is required; name, subdomain slug, package manager, framework, and dev script are auto-detected from package.json.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "cwd": {
                        "type": "string",
                        "description": "Absolute path to the project directory."
                    },
                    "name": {
                        "type": "string",
                        "description": "Optional display name. Auto-detected from package.json or folder name if omitted."
                    },
                    "slug": {
                        "type": "string",
                        "description": "Optional subdomain label for http://<slug>.localhost (lowercase alphanumeric + hyphens). Auto-generated and deduplicated if omitted."
                    },
                    "packageManager": {
                        "type": "string",
                        "enum": ["pnpm", "npm", "yarn", "bun", "custom"],
                        "description": "Optional package manager override. Auto-detected from lockfile if omitted."
                    },
                    "script": {
                        "type": "string",
                        "description": "Optional package.json script name (e.g. dev, start). Auto-detected if omitted."
                    },
                    "customCommand": {
                        "type": "string",
                        "description": "Required only when packageManager is 'custom'."
                    },
                    "portMode": {
                        "type": "string",
                        "enum": ["auto", "fixed"],
                        "description": "Port strategy. Defaults to 'auto' (allocates free port and detects actual listening port)."
                    },
                    "fixedPort": {
                        "type": "integer",
                        "minimum": 1024,
                        "maximum": 65535,
                        "description": "Fixed port number when portMode is 'fixed'."
                    },
                    "extraArgs": {
                        "type": "string",
                        "description": "Optional extra CLI flags appended to the start script."
                    },
                    "env": {
                        "type": "object",
                        "additionalProperties": { "type": "string" },
                        "description": "Optional extra environment variables."
                    },
                    "start": {
                        "type": "boolean",
                        "description": "Whether to start the app immediately after adding (defaults to true)."
                    }
                },
                "required": ["cwd"]
            }
        },
        {
            "name": "loyado_update_app",
            "description": "Update an existing Loyado app configuration identified by its id or subdomain slug.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "The app's subdomain slug (e.g. 'admin') or UUID."
                    },
                    "name": { "type": "string" },
                    "slug": { "type": "string" },
                    "cwd": { "type": "string" },
                    "packageManager": { "type": "string", "enum": ["pnpm", "npm", "yarn", "bun", "custom"] },
                    "script": { "type": "string" },
                    "customCommand": { "type": "string" },
                    "portMode": { "type": "string", "enum": ["auto", "fixed"] },
                    "fixedPort": { "type": "integer", "minimum": 1024, "maximum": 65535 },
                    "extraArgs": { "type": "string" },
                    "env": { "type": "object", "additionalProperties": { "type": "string" } }
                },
                "required": ["target"]
            }
        },
        {
            "name": "loyado_remove_app",
            "description": "Stop (if running) and remove an app from Loyado by its slug or id. Does not delete local project files.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "The app's subdomain slug or UUID."
                    }
                },
                "required": ["target"]
            }
        },
        {
            "name": "loyado_start_app",
            "description": "Start a Loyado-managed app by its slug or id and return its *.localhost URL and detected internal port.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "The app's subdomain slug or UUID."
                    }
                },
                "required": ["target"]
            }
        },
        {
            "name": "loyado_stop_app",
            "description": "Stop a running Loyado app cleanly by its slug or id.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "The app's subdomain slug or UUID."
                    }
                },
                "required": ["target"]
            }
        },
        {
            "name": "loyado_restart_app",
            "description": "Restart a Loyado app cleanly by its slug or id.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "The app's subdomain slug or UUID."
                    }
                },
                "required": ["target"]
            }
        },
        {
            "name": "loyado_get_logs",
            "description": "Read recent stdout/stderr/system console logs (ANSI stripped) for a Loyado app to diagnose startup or runtime issues.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": {
                        "type": "string",
                        "description": "The app's subdomain slug or UUID."
                    },
                    "tail": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 500,
                        "description": "Number of recent log lines to return (default 80)."
                    }
                },
                "required": ["target"]
            }
        }
    ])
}

async fn execute_tool(name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "loyado_list_apps" => {
            if let Some(info) = get_live_control_info().await {
                let (code, val) =
                    call_control_api(&info, Method::GET, "/__loyado/api/status", None).await?;
                if code >= 400 {
                    return Err(val["error"].as_str().unwrap_or("查询失败").to_string());
                }
                Ok(val)
            } else {
                Ok(offline_list_apps())
            }
        }

        "loyado_inspect_project" => {
            let cwd = args["cwd"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 cwd".to_string())?
                .to_string();
            let info = inspect_project_dir(&cwd)?;
            Ok(json!({ "ok": true, "project": info }))
        }

        "loyado_add_app" => {
            let cwd = args["cwd"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 cwd".to_string())?
                .to_string();
            if !Path::new(&cwd).is_dir() {
                return Err(format!("项目目录不存在: {cwd}"));
            }
            let should_start = args["start"].as_bool().unwrap_or(true);

            let live_opt = if should_start {
                ensure_live_control().await.ok()
            } else {
                get_live_control_info().await
            };

            if let Some(info) = live_opt {
                let mut payload = args.clone();
                if let Some(obj) = payload.as_object_mut() {
                    obj.entry("start".to_string()).or_insert(Value::Bool(true));
                }
                let (code, val) =
                    call_control_api(&info, Method::POST, "/__loyado/api/apps", Some(payload))
                        .await?;
                if code >= 400 {
                    return Err(val["error"].as_str().unwrap_or("添加应用失败").to_string());
                }
                Ok(val)
            } else {
                let req: SmartAddRequest = serde_json::from_value(args.clone())
                    .map_err(|e| format!("参数解析失败: {e}"))?;
                offline_add_app(req)
            }
        }

        "loyado_update_app" => {
            let target = args["target"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 target".to_string())?;
            let info = ensure_live_control().await?;
            let mut body = args.clone();
            if let Some(obj) = body.as_object_mut() {
                obj.remove("target");
            }
            let (code, val) = call_control_api(
                &info,
                Method::PUT,
                &format!("/__loyado/api/apps/{target}"),
                Some(body),
            )
            .await?;
            if code >= 400 {
                return Err(val["error"].as_str().unwrap_or("更新应用失败").to_string());
            }
            Ok(val)
        }

        "loyado_remove_app" => {
            let target = args["target"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 target".to_string())?;
            if let Some(info) = get_live_control_info().await {
                let (code, val) = call_control_api(
                    &info,
                    Method::DELETE,
                    &format!("/__loyado/api/apps/{target}"),
                    None,
                )
                .await?;
                if code >= 400 {
                    return Err(val["error"].as_str().unwrap_or("删除应用失败").to_string());
                }
                Ok(val)
            } else {
                offline_remove_app(target)
            }
        }

        "loyado_start_app" => {
            let target = args["target"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 target".to_string())?;
            let info = ensure_live_control().await?;
            let (code, val) = call_control_api(
                &info,
                Method::POST,
                &format!("/__loyado/api/apps/{target}/start"),
                None,
            )
            .await?;
            if code >= 400 {
                return Err(val["error"].as_str().unwrap_or("启动应用失败").to_string());
            }
            Ok(val)
        }

        "loyado_stop_app" => {
            let target = args["target"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 target".to_string())?;
            let info = ensure_live_control().await?;
            let (code, val) = call_control_api(
                &info,
                Method::POST,
                &format!("/__loyado/api/apps/{target}/stop"),
                None,
            )
            .await?;
            if code >= 400 {
                return Err(val["error"].as_str().unwrap_or("停止应用失败").to_string());
            }
            Ok(val)
        }

        "loyado_restart_app" => {
            let target = args["target"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 target".to_string())?;
            let info = ensure_live_control().await?;
            let (code, val) = call_control_api(
                &info,
                Method::POST,
                &format!("/__loyado/api/apps/{target}/restart"),
                None,
            )
            .await?;
            if code >= 400 {
                return Err(val["error"].as_str().unwrap_or("重启应用失败").to_string());
            }
            Ok(val)
        }

        "loyado_get_logs" => {
            let target = args["target"]
                .as_str()
                .ok_or_else(|| "缺少必需参数 target".to_string())?;
            let tail = args["tail"].as_u64().unwrap_or(80).clamp(1, 500);
            let info = ensure_live_control().await?;
            let (code, val) = call_control_api(
                &info,
                Method::GET,
                &format!("/__loyado/api/apps/{target}/logs?tail={tail}"),
                None,
            )
            .await?;
            if code >= 400 {
                return Err(val["error"].as_str().unwrap_or("获取日志失败").to_string());
            }
            Ok(val)
        }

        _ => Err(format!("未知工具: {name}")),
    }
}

pub async fn handle_jsonrpc_message(msg: Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);

    // Notifications (no id) require no response
    if id.is_none() {
        return None;
    }
    let id_val = id.unwrap();

    let result = match method {
        "initialize" => {
            let client_ver = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("2024-11-05");
            Ok(json!({
                "protocolVersion": client_ver,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": SERVER_NAME,
                    "version": SERVER_VERSION
                },
                "instructions": "Loyado manages local Node.js web applications with automatic http://<slug>.localhost routing. Use loyado_add_app with only `cwd` for zero-config registration and immediate startup."
            }))
        }

        "ping" => Ok(json!({})),

        "tools/list" => Ok(json!({
            "tools": mcp_tools_schema()
        })),

        "tools/call" => {
            let tool_name = params
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));

            match execute_tool(tool_name, &args).await {
                Ok(data) => Ok(json!({
                    "content": [
                        {
                            "type": "text",
                            "text": serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string())
                        }
                    ],
                    "isError": false
                })),
                Err(err) => Ok(json!({
                    "content": [
                        {
                            "type": "text",
                            "text": err
                        }
                    ],
                    "isError": true
                })),
            }
        }

        "resources/list" => Ok(json!({
            "resources": [
                {
                    "uri": "loyado://apps",
                    "name": "Loyado Managed Apps",
                    "description": "Live JSON snapshot of all local web apps managed by Loyado.",
                    "mimeType": "application/json"
                }
            ]
        })),

        "resources/read" => {
            let uri = params.get("uri").and_then(|u| u.as_str()).unwrap_or("");
            if uri == "loyado://apps" {
                let data = execute_tool("loyado_list_apps", &json!({}))
                    .await
                    .unwrap_or_else(|e| json!({ "error": e }));
                Ok(json!({
                    "contents": [
                        {
                            "uri": "loyado://apps",
                            "mimeType": "application/json",
                            "text": serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string())
                        }
                    ]
                }))
            } else {
                Err((-32602, format!("Unknown resource URI: {uri}")))
            }
        }

        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    Some(match result {
        Ok(res) => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": res
        }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": {
                "code": code,
                "message": message
            }
        }),
    })
}

/// Entrypoint for `loyado --mcp`: runs a pure JSON-RPC 2.0 MCP server over stdio.
pub fn run_stdio_mcp_server() -> i32 {
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Failed to start Tokio runtime: {e}");
            return 1;
        }
    };

    rt.block_on(async {
        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut lines = BufReader::new(stdin).lines();

        while let Ok(Some(line)) = lines.next_line().await {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let parsed: Value = match serde_json::from_str(trimmed) {
                Ok(v) => v,
                Err(e) => {
                    let err_resp = json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": format!("Parse error: {e}") }
                    });
                    let _ = stdout
                        .write_all(format!("{}\n", err_resp).as_bytes())
                        .await;
                    let _ = stdout.flush().await;
                    continue;
                }
            };

            if let Some(resp) = handle_jsonrpc_message(parsed).await {
                let _ = stdout.write_all(format!("{}\n", resp).as_bytes()).await;
                let _ = stdout.flush().await;
            }
        }
    });

    0
}

/// Entrypoint for `loyado --cli <subcommand> ...`: allows Agent Skills or shell users
/// to control Loyado directly with JSON output.
pub fn run_cli(args: &[String]) -> i32 {
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Failed to start Tokio runtime: {e}");
            return 1;
        }
    };

    rt.block_on(async {
        let Some(cmd) = args.first().map(|s| s.as_str()) else {
            eprintln!(
                "Usage: loyado --cli <list|inspect|add|start|stop|restart|remove|logs> [args]"
            );
            return 2;
        };

        let res: Result<Value, String> = match cmd {
            "list" => execute_tool("loyado_list_apps", &json!({})).await,
            "inspect" => {
                let Some(dir) = args.get(1) else {
                    return fail("Usage: loyado --cli inspect <dir>");
                };
                execute_tool("loyado_inspect_project", &json!({ "cwd": dir })).await
            }
            "add" => {
                let Some(dir) = args.get(1) else {
                    return fail("Usage: loyado --cli add <dir> [--name N] [--slug S] [--script S] [--pm PM] [--command CMD] [--port P] [--no-start]");
                };
                let mut payload = serde_json::Map::new();
                payload.insert("cwd".into(), Value::String(dir.clone()));
                let mut i = 2usize;
                let mut start = true;
                let mut env_map: HashMap<String, String> = HashMap::new();

                while i < args.len() {
                    match args[i].as_str() {
                        "--name" if i + 1 < args.len() => {
                            payload.insert("name".into(), Value::String(args[i + 1].clone()));
                            i += 2;
                        }
                        "--slug" if i + 1 < args.len() => {
                            payload.insert("slug".into(), Value::String(args[i + 1].clone()));
                            i += 2;
                        }
                        "--script" if i + 1 < args.len() => {
                            payload.insert("script".into(), Value::String(args[i + 1].clone()));
                            i += 2;
                        }
                        "--pm" if i + 1 < args.len() => {
                            if let Some(pm) = parse_pm(&args[i + 1]) {
                                payload.insert(
                                    "packageManager".into(),
                                    Value::String(pm.as_str().to_string()),
                                );
                            }
                            i += 2;
                        }
                        "--command" if i + 1 < args.len() => {
                            payload.insert("packageManager".into(), Value::String("custom".into()));
                            payload.insert(
                                "customCommand".into(),
                                Value::String(args[i + 1].clone()),
                            );
                            i += 2;
                        }
                        "--port" if i + 1 < args.len() => {
                            if let Ok(p) = args[i + 1].parse::<u16>() {
                                payload.insert("portMode".into(), Value::String("fixed".into()));
                                payload.insert("fixedPort".into(), Value::Number(p.into()));
                            }
                            i += 2;
                        }
                        "--port-mode" if i + 1 < args.len() => {
                            if let Some(pm) = parse_port_mode(&args[i + 1]) {
                                let mode = if pm == PortMode::Fixed { "fixed" } else { "auto" };
                                payload.insert("portMode".into(), Value::String(mode.into()));
                            }
                            i += 2;
                        }
                        "--extra-args" if i + 1 < args.len() => {
                            payload.insert("extraArgs".into(), Value::String(args[i + 1].clone()));
                            i += 2;
                        }
                        "--env" if i + 1 < args.len() => {
                            if let Some((k, v)) = args[i + 1].split_once('=') {
                                env_map.insert(k.to_string(), v.to_string());
                            }
                            i += 2;
                        }
                        "--no-start" => {
                            start = false;
                            i += 1;
                        }
                        _ => {
                            i += 1;
                        }
                    }
                }
                payload.insert("start".into(), Value::Bool(start));
                if !env_map.is_empty() {
                    payload.insert("env".into(), serde_json::to_value(env_map).unwrap());
                }
                execute_tool("loyado_add_app", &Value::Object(payload)).await
            }
            "start" => {
                let Some(t) = args.get(1) else {
                    return fail("Usage: loyado --cli start <slug_or_id>");
                };
                execute_tool("loyado_start_app", &json!({ "target": t })).await
            }
            "stop" => {
                let Some(t) = args.get(1) else {
                    return fail("Usage: loyado --cli stop <slug_or_id>");
                };
                execute_tool("loyado_stop_app", &json!({ "target": t })).await
            }
            "restart" => {
                let Some(t) = args.get(1) else {
                    return fail("Usage: loyado --cli restart <slug_or_id>");
                };
                execute_tool("loyado_restart_app", &json!({ "target": t })).await
            }
            "remove" => {
                let Some(t) = args.get(1) else {
                    return fail("Usage: loyado --cli remove <slug_or_id>");
                };
                execute_tool("loyado_remove_app", &json!({ "target": t })).await
            }
            "logs" => {
                let Some(t) = args.get(1) else {
                    return fail("Usage: loyado --cli logs <slug_or_id> [--tail 80]");
                };
                let tail: u64 = args
                    .windows(2)
                    .find_map(|w| if w[0] == "--tail" { w[1].parse().ok() } else { None })
                    .unwrap_or(80);
                execute_tool("loyado_get_logs", &json!({ "target": t, "tail": tail })).await
            }
            other => Err(format!("未知子命令: {other}")),
        };

        match res {
            Ok(v) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string())
                );
                0
            }
            Err(e) => {
                eprintln!("{}", json!({ "ok": false, "error": e }));
                1
            }
        }
    })
}

fn fail(msg: &str) -> i32 {
    eprintln!("{msg}");
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mcp_initialize_and_tools_list() {
        let init = handle_jsonrpc_message(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1.0" }
            }
        }))
        .await
        .unwrap();

        assert_eq!(init["result"]["serverInfo"]["name"], "loyado");
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");

        let tools = handle_jsonrpc_message(json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        }))
        .await
        .unwrap();

        let list = tools["result"]["tools"].as_array().unwrap();
        assert!(list.iter().any(|t| t["name"] == "loyado_add_app"));
        assert!(list.iter().any(|t| t["name"] == "loyado_list_apps"));
        assert!(list.iter().any(|t| t["name"] == "loyado_get_logs"));
    }

    #[tokio::test]
    async fn test_mcp_inspect_current_workspace() {
        let workspace_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .to_string_lossy()
            .to_string();

        let resp = handle_jsonrpc_message(json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "loyado_inspect_project",
                "arguments": {
                    "cwd": workspace_dir
                }
            }
        }))
        .await
        .unwrap();

        assert_eq!(resp["result"]["isError"], false);
        let text = resp["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("loyado"));
        assert!(text.contains("Vite"));
    }
}

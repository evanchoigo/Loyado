use crate::control_api::handle_control_api;
use crate::models::AppStatus;
use crate::process_manager::{AppState, RouteLookup};
use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::header::{HeaderValue, CONNECTION, HOST, LOCATION, UPGRADE};
use hyper::server::conn::http1 as server_http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};

type ProxyBody = BoxBody<Bytes, hyper::Error>;

fn full_body(s: impl Into<Bytes>) -> ProxyBody {
    Full::new(s.into())
        .map_err(|never| match never {})
        .boxed()
}

pub async fn start_proxy_servers(state: Arc<AppState>, port: u16) -> Result<(), String> {
    let addr_v4: SocketAddr = ([127, 0, 0, 1], port).into();
    let listener_v4 = TcpListener::bind(addr_v4)
        .await
        .map_err(|e| format!("无法绑定代理端口 127.0.0.1:{port}: {e}"))?;

    state.proxy_bound_port.store(port, Ordering::Relaxed);

    let state_v4 = Arc::clone(&state);
    tokio::spawn(async move {
        accept_loop(listener_v4, state_v4).await;
    });

    // Also bind IPv6 loopback so browsers resolving *.localhost -> ::1 connect immediately
    let addr_v6: SocketAddr = ([0, 0, 0, 0, 0, 0, 0, 1], port).into();
    if let Ok(listener_v6) = TcpListener::bind(addr_v6).await {
        let state_v6 = Arc::clone(&state);
        tokio::spawn(async move {
            accept_loop(listener_v6, state_v6).await;
        });
    }

    Ok(())
}

async fn accept_loop(listener: TcpListener, state: Arc<AppState>) {
    loop {
        let Ok((stream, _peer)) = listener.accept().await else {
            continue;
        };
        let io = TokioIo::new(stream);
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            let service = service_fn(move |req: Request<Incoming>| {
                let st = Arc::clone(&st);
                async move { handle_request(req, st).await }
            });
            let _ = server_http1::Builder::new()
                .preserve_header_case(true)
                .title_case_headers(true)
                .serve_connection(io, service)
                .with_upgrades()
                .await;
        });
    }
}

fn extract_subdomain_slug(host_header: &str) -> Option<String> {
    let host_no_port = if host_header.starts_with('[') {
        host_header
            .split(']')
            .next()
            .unwrap_or(host_header)
            .trim_start_matches('[')
    } else {
        host_header.split(':').next().unwrap_or(host_header)
    }
    .trim()
    .trim_end_matches('.')
    .to_lowercase();

    if let Some(prefix) = host_no_port.strip_suffix(".localhost") {
        if !prefix.is_empty() {
            // Support multi-level prefix like api.myapp.localhost -> match full prefix first or last segment
            return Some(prefix.to_string());
        }
    }
    None
}

async fn connect_upstream(port: u16) -> std::io::Result<TcpStream> {
    if let Ok(stream) = TcpStream::connect(("127.0.0.1", port)).await {
        return Ok(stream);
    }
    TcpStream::connect(("::1", port)).await
}

fn is_websocket_upgrade(req: &Request<Incoming>) -> bool {
    let has_upgrade_conn = req
        .headers()
        .get(CONNECTION)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_lowercase().contains("upgrade"))
        .unwrap_or(false);
    let has_upgrade_hdr = req.headers().contains_key(UPGRADE);
    has_upgrade_conn && has_upgrade_hdr
}

fn is_control_host(host_header: &str) -> bool {
    let host_no_port = if host_header.starts_with('[') {
        host_header
            .split(']')
            .next()
            .unwrap_or(host_header)
            .trim_start_matches('[')
    } else {
        host_header.split(':').next().unwrap_or(host_header)
    }
    .trim()
    .trim_end_matches('.')
    .to_lowercase();

    matches!(
        host_no_port.as_str(),
        "127.0.0.1" | "localhost" | "::1" | "api.loyado.localhost"
    )
}

async fn handle_request(
    req: Request<Incoming>,
    state: Arc<AppState>,
) -> Result<Response<ProxyBody>, hyper::Error> {
    // Health endpoint for verifying port 80 forwarding without root privileges
    if req.headers().get("x-loyado-health").is_some() && req.uri().path() == "/__loyado_health" {
        return Ok(Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/plain; charset=utf-8")
            .header("x-loyado-proxy", "ok")
            .body(full_body("loyado-ok"))
            .unwrap());
    }

    let original_host = req
        .headers()
        .get(HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost")
        .to_string();

    // Authenticated localhost Control API for MCP Server / CLI / AI Agent integrations
    if req.uri().path().starts_with("/__loyado/api/") && is_control_host(&original_host) {
        let provided_token = req
            .headers()
            .get("x-loyado-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if provided_token != state.control_token {
            let body = serde_json::json!({ "error": "Unauthorized: missing or invalid X-Loyado-Token" }).to_string();
            return Ok(Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .header("content-type", "application/json; charset=utf-8")
                .body(full_body(body))
                .unwrap());
        }

        let method = req.method().as_str().to_string();
        let path = req.uri().path().to_string();
        let query = req.uri().query().map(|q| q.to_string());
        let body_bytes = match req.into_body().collect().await {
            Ok(collected) => collected.to_bytes(),
            Err(_) => Bytes::new(),
        };

        let (code, payload) =
            handle_control_api(&method, &path, query.as_deref(), &body_bytes, state).await;
        let status = StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        return Ok(Response::builder()
            .status(status)
            .header("content-type", "application/json; charset=utf-8")
            .header("cache-control", "no-store")
            .body(full_body(payload.to_string()))
            .unwrap());
    }

    let Some(slug) = extract_subdomain_slug(&original_host) else {
        return Ok(render_directory_page(&state, &original_host, None).await);
    };

    match state.find_route_target(&slug).await {
        RouteLookup::Running {
            app,
            port,
            starting,
        } => {
            proxy_to_upstream(req, port, &original_host, &app.name, &app.slug, starting).await
        }
        RouteLookup::Inactive { app, runtime } => {
            let status_label = match runtime.status {
                AppStatus::Error => "异常退出",
                _ => "未启动",
            };
            let detail = runtime.last_error.unwrap_or_else(|| {
                "请在 Loyado 主窗口或顶部菜单栏托盘中启动该应用后刷新页面。".to_string()
            });
            Ok(render_status_page(
                StatusCode::SERVICE_UNAVAILABLE,
                &app.name,
                &format!("http://{}.localhost", app.slug),
                status_label,
                &detail,
                false,
            ))
        }
        RouteLookup::NotFound => {
            Ok(render_directory_page(&state, &original_host, Some(&slug)).await)
        }
    }
}

async fn proxy_to_upstream(
    mut req: Request<Incoming>,
    target_port: u16,
    original_host: &str,
    app_name: &str,
    slug: &str,
    is_starting: bool,
) -> Result<Response<ProxyBody>, hyper::Error> {
    let Ok(upstream_stream) = connect_upstream(target_port).await else {
        if is_starting {
            return Ok(render_status_page(
                StatusCode::SERVICE_UNAVAILABLE,
                app_name,
                &format!("http://{slug}.localhost"),
                "正在启动中",
                "本地服务正在初始化端口，页面将在 1 秒后自动刷新。",
                true,
            ));
        }
        return Ok(render_status_page(
            StatusCode::BAD_GATEWAY,
            app_name,
            &format!("http://{slug}.localhost"),
            "无法连接本地服务",
            &format!(
                "无法连接到目标端口 127.0.0.1:{target_port}，请检查 Loyado 中的应用日志确认服务是否就绪。"
            ),
            false,
        ));
    };

    let wants_upgrade = is_websocket_upgrade(&req);
    let client_upgrade = if wants_upgrade {
        Some(hyper::upgrade::on(&mut req))
    } else {
        None
    };

    // Inject standard forwarding headers while keeping original Host (so *.localhost works cleanly)
    if let Ok(hv) = HeaderValue::from_str(original_host) {
        req.headers_mut().insert("x-forwarded-host", hv);
    }
    req.headers_mut()
        .insert("x-forwarded-proto", HeaderValue::from_static("http"));
    req.headers_mut()
        .insert("x-forwarded-for", HeaderValue::from_static("127.0.0.1"));

    let io = TokioIo::new(upstream_stream);
    let handshake = hyper::client::conn::http1::Builder::new()
        .preserve_header_case(true)
        .title_case_headers(true)
        .handshake(io)
        .await;

    let (mut sender, conn) = match handshake {
        Ok(pair) => pair,
        Err(e) => {
            return Ok(render_status_page(
                StatusCode::BAD_GATEWAY,
                app_name,
                &format!("http://{slug}.localhost"),
                "代理握手失败",
                &format!("上游连接错误: {e}"),
                false,
            ));
        }
    };

    tokio::spawn(async move {
        let _ = conn.with_upgrades().await;
    });

    let mut upstream_resp = match sender.send_request(req).await {
        Ok(r) => r,
        Err(e) => {
            return Ok(render_status_page(
                StatusCode::BAD_GATEWAY,
                app_name,
                &format!("http://{slug}.localhost"),
                "上游响应中断",
                &format!("请求转发失败: {e}"),
                false,
            ));
        }
    };

    // Handle 101 Switching Protocols (WebSockets / Vite HMR / Next HMR)
    if upstream_resp.status() == StatusCode::SWITCHING_PROTOCOLS {
        if let Some(req_upgrade) = client_upgrade {
            let resp_upgrade = hyper::upgrade::on(&mut upstream_resp);
            tokio::spawn(async move {
                if let (Ok(client_upgraded), Ok(upstream_upgraded)) =
                    tokio::join!(req_upgrade, resp_upgrade)
                {
                    let mut client_io = TokioIo::new(client_upgraded);
                    let mut upstream_io = TokioIo::new(upstream_upgraded);
                    let _ = tokio::io::copy_bidirectional(&mut client_io, &mut upstream_io).await;
                }
            });
        }
    }

    // Rewrite absolute Location redirects pointing to internal loopback port back to *.localhost
    if let Some(loc) = upstream_resp.headers().get(LOCATION).and_then(|v| v.to_str().ok()) {
        let prefixes = [
            format!("http://127.0.0.1:{target_port}"),
            format!("http://localhost:{target_port}"),
            format!("http://[::1]:{target_port}"),
        ];
        for p in prefixes {
            if let Some(rest) = loc.strip_prefix(&p) {
                let rewritten = format!("http://{original_host}{rest}");
                if let Ok(val) = HeaderValue::from_str(&rewritten) {
                    upstream_resp.headers_mut().insert(LOCATION, val);
                }
                break;
            }
        }
    }

    let (parts, body) = upstream_resp.into_parts();
    Ok(Response::from_parts(parts, body.boxed()))
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_status_page(
    status: StatusCode,
    app_name: &str,
    url: &str,
    badge: &str,
    message: &str,
    auto_reload: bool,
) -> Response<ProxyBody> {
    let refresh_meta = if auto_reload {
        r#"<meta http-equiv="refresh" content="1">"#
    } else {
        ""
    };
    let html = format!(
        r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
{refresh_meta}
<title>{app} · Loyado</title>
<style>
  :root {{ color-scheme: light dark; --bg: #f6f7f9; --surface: #ffffff; --text: #111827; --muted: #6b7280; --border: #e5e7eb; --accent: #0f766e; }}
  @media (prefers-color-scheme: dark) {{
    :root {{ --bg: #0f1115; --surface: #181b21; --text: #f3f4f6; --muted: #9ca3af; --border: #2a2f3a; --accent: #34d399; }}
  }}
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; min-height: 100vh; display: grid; place-items: center; background: var(--bg); color: var(--text); font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Helvetica Neue", sans-serif; padding: 24px; }}
  main {{ width: 100%; max-width: 460px; background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 28px; }}
  .brand {{ font-size: 13px; font-weight: 600; color: var(--muted); margin-bottom: 14px; display: flex; justify-content: space-between; }}
  .status {{ color: var(--accent); }}
  h1 {{ margin: 0 0 8px; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }}
  .url {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 13px; color: var(--muted); margin-bottom: 16px; }}
  p {{ margin: 0 0 20px; font-size: 14px; line-height: 1.6; color: var(--muted); }}
  button {{ appearance: none; border: 1px solid var(--border); background: transparent; color: var(--text); font-size: 13px; font-weight: 500; padding: 8px 14px; border-radius: 8px; cursor: pointer; }}
  button:hover {{ border-color: var(--accent); }}
</style>
</head>
<body>
  <main>
    <div class="brand"><span>Loyado Local Router</span><span class="status">{badge}</span></div>
    <h1>{app}</h1>
    <div class="url">{url}</div>
    <p>{msg}</p>
    <button onclick="location.reload()">刷新页面</button>
  </main>
</body>
</html>"#,
        app = escape_html(app_name),
        url = escape_html(url),
        badge = escape_html(badge),
        msg = escape_html(message),
    );

    Response::builder()
        .status(status)
        .header("content-type", "text/html; charset=utf-8")
        .header("cache-control", "no-store")
        .body(full_body(html))
        .unwrap()
}

async fn render_directory_page(
    state: &AppState,
    original_host: &str,
    unknown_slug: Option<&str>,
) -> Response<ProxyBody> {
    let apps = state.apps.read().await.clone();
    let runtimes = state.runtimes.read().await.clone();
    let host_port_suffix = original_host
        .split_once(':')
        .map(|(_, p)| format!(":{p}"))
        .unwrap_or_default();

    let mut rows = String::new();
    for app in &apps {
        let rt = runtimes.get(&app.id);
        let running = rt
            .map(|r| matches!(r.status, AppStatus::Running | AppStatus::Starting))
            .unwrap_or(false);
        let dot_class = if running { "on" } else { "off" };
        let status_txt = if running { "运行中" } else { "已停止" };
        let href = format!("http://{}.localhost{}", app.slug, host_port_suffix);
        rows.push_str(&format!(
            r#"<a class="row" href="{href}">
                <span class="left"><span class="dot {dot_class}"></span><span class="name">{name}</span></span>
                <span class="right"><span class="host">{slug}.localhost</span><span class="st">{status_txt}</span></span>
              </a>"#,
            href = escape_html(&href),
            name = escape_html(&app.name),
            slug = escape_html(&app.slug),
        ));
    }

    if rows.is_empty() {
        rows.push_str(r#"<div class="empty">暂未添加本地应用，请在 Loyado 桌面端添加项目。</div>"#);
    }

    let heading = match unknown_slug {
        Some(s) => format!("未找到路由 {}.localhost", escape_html(s)),
        None => "Loyado 本地路由目录".to_string(),
    };
    let status_code = if unknown_slug.is_some() {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::OK
    };

    let html = format!(
        r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>Loyado</title>
<style>
  :root {{ color-scheme: light dark; --bg: #f6f7f9; --surface: #ffffff; --text: #111827; --muted: #6b7280; --border: #e5e7eb; --ok: #10b981; }}
  @media (prefers-color-scheme: dark) {{
    :root {{ --bg: #0f1115; --surface: #181b21; --text: #f3f4f6; --muted: #9ca3af; --border: #2a2f3a; --ok: #34d399; }}
  }}
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; min-height: 100vh; display: grid; place-items: center; background: var(--bg); color: var(--text); font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif; padding: 24px; }}
  main {{ width: 100%; max-width: 560px; background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 24px; }}
  h1 {{ margin: 0 0 16px; font-size: 19px; font-weight: 600; letter-spacing: -0.02em; }}
  .list {{ display: flex; flex-direction: column; gap: 6px; }}
  .row {{ display: flex; align-items: center; justify-content: space-between; text-decoration: none; color: inherit; padding: 11px 12px; border: 1px solid var(--border); border-radius: 9px; }}
  .row:hover {{ border-color: var(--ok); }}
  .left, .right {{ display: flex; align-items: center; gap: 10px; }}
  .dot {{ width: 8px; height: 8px; border-radius: 99px; background: var(--muted); opacity: 0.45; }}
  .dot.on {{ background: var(--ok); opacity: 1; }}
  .name {{ font-size: 14px; font-weight: 500; }}
  .host {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; color: var(--muted); }}
  .st {{ font-size: 12px; color: var(--muted); }}
  .empty {{ font-size: 14px; color: var(--muted); padding: 12px 0; }}
</style>
</head>
<body>
  <main>
    <h1>{heading}</h1>
    <div class="list">{rows}</div>
  </main>
</body>
</html>"#
    );

    Response::builder()
        .status(status_code)
        .header("content-type", "text/html; charset=utf-8")
        .header("cache-control", "no-store")
        .body(full_body(html))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AppConfig, AppRuntime, PackageManager, PortMode};
    use std::collections::HashMap;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn test_extract_subdomain_slug() {
        assert_eq!(
            extract_subdomain_slug("my-app.localhost"),
            Some("my-app".to_string())
        );
        assert_eq!(
            extract_subdomain_slug("My-App.localhost:18080"),
            Some("my-app".to_string())
        );
        assert_eq!(extract_subdomain_slug("localhost:18080"), None);
        assert_eq!(extract_subdomain_slug("127.0.0.1:18080"), None);
    }

    #[tokio::test]
    async fn test_proxy_end_to_end_routing() {
        // 1. Start mock upstream HTTP server
        let upstream_listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let upstream_port = upstream_listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = upstream_listener.accept().await {
                tokio::spawn(async move {
                    let mut buf = [0u8; 2048];
                    let _ = sock.read(&mut buf).await;
                    let resp = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 14\r\nConnection: close\r\n\r\nhello-upstream";
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        // 2. Prepare AppState with one running app & one stopped app
        let state = AppState::load();
        {
            let mut apps = state.apps.write().await;
            apps.clear();
            apps.push(AppConfig {
                id: "t1".into(),
                name: "Demo Web".into(),
                slug: "demo-web".into(),
                cwd: "/tmp".into(),
                package_manager: PackageManager::Pnpm,
                script: Some("dev".into()),
                custom_command: None,
                framework: Some("Vite".into()),
                port_mode: PortMode::Auto,
                fixed_port: None,
                extra_args: String::new(),
                env: HashMap::new(),
                created_at: 0,
                updated_at: 0,
            });
            apps.push(AppConfig {
                id: "t2".into(),
                name: "Stopped Web".into(),
                slug: "stopped-web".into(),
                cwd: "/tmp".into(),
                package_manager: PackageManager::Npm,
                script: Some("dev".into()),
                custom_command: None,
                framework: None,
                port_mode: PortMode::Auto,
                fixed_port: None,
                extra_args: String::new(),
                env: HashMap::new(),
                created_at: 0,
                updated_at: 0,
            });
        }
        {
            let mut rts = state.runtimes.write().await;
            rts.insert(
                "t1".into(),
                AppRuntime {
                    app_id: "t1".into(),
                    status: AppStatus::Running,
                    pid: Some(1),
                    assigned_port: Some(upstream_port),
                    detected_port: Some(upstream_port),
                    active_port: Some(upstream_port),
                    started_at: Some(0),
                    exit_code: None,
                    last_error: None,
                },
            );
            rts.insert("t2".into(), AppRuntime::stopped("t2".into()));
        }

        // 3. Pick a free proxy port and start Loyado proxy
        let probe = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let proxy_port = probe.local_addr().unwrap().port();
        drop(probe);
        start_proxy_servers(Arc::clone(&state), proxy_port)
            .await
            .unwrap();

        async fn send_raw(port: u16, req: &str) -> String {
            let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
            s.write_all(req.as_bytes()).await.unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).await.unwrap();
            out
        }

        // Case A: Health endpoint
        let health = send_raw(
            proxy_port,
            "GET /__loyado_health HTTP/1.1\r\nHost: health.loyado.localhost\r\nX-Loyado-Health: 1\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(health.contains("200 OK") && health.contains("loyado-ok"));

        // Case B: Running subdomain routed to upstream
        let proxied = send_raw(
            proxy_port,
            "GET /hello HTTP/1.1\r\nHost: demo-web.localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(proxied.contains("200 OK") && proxied.contains("hello-upstream"));

        // Case C: Stopped app returns 503 status page
        let stopped = send_raw(
            proxy_port,
            "GET / HTTP/1.1\r\nHost: stopped-web.localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(stopped.contains("503 Service Unavailable") && stopped.contains("Stopped Web"));

        // Case D: Unknown subdomain returns 404 directory page
        let missing = send_raw(
            proxy_port,
            "GET / HTTP/1.1\r\nHost: unknown.localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(missing.contains("404 Not Found") && missing.contains("demo-web.localhost"));

        // Case E: Control API rejects unauthorized requests
        let unauth = send_raw(
            proxy_port,
            "GET /__loyado/api/status HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(unauth.contains("401 Unauthorized"));

        // Case F: Control API succeeds with valid X-Loyado-Token
        let auth_req = format!(
            "GET /__loyado/api/status HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Loyado-Token: {}\r\nConnection: close\r\n\r\n",
            state.control_token
        );
        let auth_ok = send_raw(proxy_port, &auth_req).await;
        assert!(auth_ok.contains("200 OK") && auth_ok.contains("demo-web"));
    }
}

use crate::models::{AppConfig, PackageManager, PortMode};
use regex::Regex;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

const AUTO_PORT_START: u16 = 41000;
const AUTO_PORT_END: u16 = 48999;

pub fn is_port_free(port: u16) -> bool {
    let v4 = TcpListener::bind(("127.0.0.1", port)).is_ok();
    if !v4 {
        return false;
    }
    // Also ensure IPv6 loopback isn't holding the same port
    match TcpListener::bind(("::1", port)) {
        Ok(_) => true,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => false,
        Err(_) => true, // IPv6 disabled on host
    }
}

pub fn allocate_free_port(reserved: &HashSet<u16>, proxy_port: u16) -> Result<u16, String> {
    for port in AUTO_PORT_START..=AUTO_PORT_END {
        if port == proxy_port || reserved.contains(&port) {
            continue;
        }
        if is_port_free(port) {
            return Ok(port);
        }
    }
    Err("未能找到可用的本地空闲端口".to_string())
}

pub fn is_port_accepting(port: u16) -> bool {
    let timeout = Duration::from_millis(120);
    let v4 = SocketAddr::from(([127, 0, 0, 1], port));
    if TcpStream::connect_timeout(&v4, timeout).is_ok() {
        return true;
    }
    let v6 = SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], port));
    TcpStream::connect_timeout(&v6, timeout).is_ok()
}

pub fn read_script_body(cwd: &str, script_name: &str) -> Option<String> {
    let pkg_path = Path::new(cwd).join("package.json");
    let raw = fs::read_to_string(pkg_path).ok()?;
    let json: Value = serde_json::from_str(&raw).ok()?;
    json.get("scripts")?
        .get(script_name)?
        .as_str()
        .map(|s| s.to_string())
}

fn script_needs_explicit_port_flag(script_body: &str, framework: Option<&str>) -> bool {
    let lower = script_body.to_lowercase();
    if lower.contains("--port") || lower.contains(" -p ") || lower.ends_with(" -p") {
        return false;
    }
    if lower.contains("vite")
        || lower.contains("astro")
        || lower.contains("svelte-kit")
        || lower.contains("react-router dev")
        || lower.contains("remix vite:dev")
    {
        return true;
    }
    matches!(
        framework,
        Some("Vite") | Some("Astro") | Some("SvelteKit")
    )
}

fn split_simple_args(raw: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for ch in raw.chars() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            c if c.is_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

pub struct LaunchCommand {
    pub program: String,
    pub args: Vec<String>,
    pub display: String,
}

pub fn build_launch_command(app: &AppConfig, assigned_port: u16) -> LaunchCommand {
    let extra_args = split_simple_args(&app.extra_args);

    if app.package_manager == PackageManager::Custom {
        let mut cmd_str = app
            .custom_command
            .clone()
            .unwrap_or_default()
            .trim()
            .to_string();
        if !app.extra_args.trim().is_empty() {
            cmd_str = format!("{} {}", cmd_str, app.extra_args.trim());
        }
        return LaunchCommand {
            program: "/bin/zsh".to_string(),
            args: vec!["-c".to_string(), cmd_str.clone()],
            display: cmd_str,
        };
    }

    let script_name = app
        .script
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "dev".to_string());

    let script_body = read_script_body(&app.cwd, &script_name).unwrap_or_default();
    let extra_has_port = extra_args
        .iter()
        .any(|a| a == "--port" || a == "-p" || a.starts_with("--port="));

    let should_pass_port_flag = !extra_has_port
        && (app.port_mode == PortMode::Auto || app.fixed_port.is_some())
        && script_needs_explicit_port_flag(&script_body, app.framework.as_deref());

    let program = app.package_manager.as_str().to_string();
    let mut args: Vec<String> = match app.package_manager {
        PackageManager::Npm => vec!["run".to_string(), script_name.clone()],
        PackageManager::Pnpm => vec!["run".to_string(), script_name.clone()],
        PackageManager::Bun => vec!["run".to_string(), script_name.clone()],
        PackageManager::Yarn => vec![script_name.clone()],
        PackageManager::Custom => unreachable!(),
    };

    let mut passthrough: Vec<String> = Vec::new();
    if should_pass_port_flag {
        passthrough.push("--port".to_string());
        passthrough.push(assigned_port.to_string());
    }
    passthrough.extend(extra_args);

    if !passthrough.is_empty() {
        if app.package_manager == PackageManager::Npm {
            args.push("--".to_string());
        }
        args.extend(passthrough);
    }

    let display = format!("{} {}", program, args.join(" "));
    LaunchCommand {
        program,
        args,
        display,
    }
}

pub fn strip_ansi(input: &str) -> String {
    static ANSI_RE: OnceLock<Regex> = OnceLock::new();
    let re = ANSI_RE.get_or_init(|| {
        Regex::new(r"\x1B\[[0-9;?]*[ -/]*[@-~]|\x1B\][^\x07]*(\x07|\x1B\\)").unwrap()
    });
    re.replace_all(input, "").to_string()
}

pub fn extract_port_from_log_line(raw_line: &str, proxy_port: u16) -> Option<u16> {
    let line = strip_ansi(raw_line);

    static URL_RE: OnceLock<Regex> = OnceLock::new();
    let url_re = URL_RE.get_or_init(|| {
        Regex::new(r"(?i)https?://(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\]|\[::\]):(\d{2,5})")
            .unwrap()
    });
    if let Some(cap) = url_re.captures(&line) {
        if let Ok(port) = cap[1].parse::<u16>() {
            if port >= 1024 && port != proxy_port {
                return Some(port);
            }
        }
    }

    static LISTEN_RE: OnceLock<Regex> = OnceLock::new();
    let listen_re = LISTEN_RE.get_or_init(|| {
        Regex::new(r"(?i)(?:listening\s+on|started\s+server\s+on|running\s+(?:at|on)|port)\s*[:=]?\s*(?:(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\]|\[::\])?:)?(\d{4,5})\b")
            .unwrap()
    });
    if let Some(cap) = listen_re.captures(&line) {
        if let Ok(port) = cap[1].parse::<u16>() {
            if port >= 1024 && port != proxy_port {
                return Some(port);
            }
        }
    }

    None
}

/// Discover any TCP port actively listened to by any process in the given process group.
pub fn detect_listening_port_for_pgid(pgid: u32, proxy_port: u16) -> Option<u16> {
    let mut pids: Vec<String> = vec![pgid.to_string()];

    if let Ok(out) = Command::new("pgrep")
        .args(["-g", &pgid.to_string()])
        .output()
    {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines() {
                let p = line.trim();
                if !p.is_empty() && !pids.iter().any(|existing| existing == p) {
                    pids.push(p.to_string());
                }
            }
        }
    }

    let pid_arg = pids.join(",");
    let output = Command::new("lsof")
        .args(["-nP", "-a", "-iTCP", "-sTCP:LISTEN", "-Fn", "-p", &pid_arg])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    static LSOF_PORT_RE: OnceLock<Regex> = OnceLock::new();
    let re = LSOF_PORT_RE.get_or_init(|| Regex::new(r":(\d{2,5})$").unwrap());

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix('n') {
            if let Some(cap) = re.captures(rest.trim()) {
                if let Ok(port) = cap[1].parse::<u16>() {
                    if port >= 1024 && port != proxy_port {
                        return Some(port);
                    }
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_port_from_vite_and_next_logs() {
        let vite = "\x1b[32m  ➜  Local:   \x1b[36mhttp://localhost:\x1b[1m5173\x1b[22m/\x1b[39m";
        assert_eq!(extract_port_from_log_line(vite, 18080), Some(5173));

        let next = "  - Local:        http://localhost:3000";
        assert_eq!(extract_port_from_log_line(next, 18080), Some(3000));

        let express = "Server listening on port 4201";
        assert_eq!(extract_port_from_log_line(express, 18080), Some(4201));

        let ipv6 = "ready at http://[::1]:4321/";
        assert_eq!(extract_port_from_log_line(ipv6, 18080), Some(4321));
    }
}

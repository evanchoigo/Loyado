use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

static BASE_SHELL_ENV: OnceLock<HashMap<String, String>> = OnceLock::new();

/// Resolve the user's macOS login shell environment so GUI-launched Loyado
/// can find nvm / fnm / volta / pnpm / bun / homebrew binaries reliably.
pub fn get_base_shell_env() -> &'static HashMap<String, String> {
    BASE_SHELL_ENV.get_or_init(resolve_shell_env_inner)
}

fn resolve_shell_env_inner() -> HashMap<String, String> {
    let mut env_map: HashMap<String, String> = std::env::vars().collect();

    let shell = env_map
        .get("SHELL")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/zsh".to_string());

    // Capture login + interactive-like PATH via login shell (bounded, non-interactive)
    if let Ok(output) = Command::new(&shell)
        .args(["-l", "-c", "env -0"])
        .output()
    {
        if output.status.success() {
            for entry in output.stdout.split(|b| *b == 0) {
                if let Ok(line) = std::str::from_utf8(entry) {
                    if let Some((k, v)) = line.split_once('=') {
                        if !k.is_empty() {
                            env_map.insert(k.to_string(), v.to_string());
                        }
                    }
                }
            }
        }
    }

    // Ensure common macOS Node/tool bin paths are included even if not in non-interactive login profile
    let mut path_parts: Vec<String> = env_map
        .get("PATH")
        .map(|p| p.split(':').map(|s| s.to_string()).collect())
        .unwrap_or_default();

    if let Some(home) = dirs::home_dir() {
        let mut extra_paths: Vec<PathBuf> = vec![
            home.join(".bun/bin"),
            home.join(".volta/bin"),
            home.join(".fnm"),
            home.join(".local/bin"),
            home.join("Library/pnpm"),
            home.join(".pnpm-global/bin"),
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/opt/homebrew/sbin"),
            PathBuf::from("/usr/local/bin"),
        ];

        // If nvm is installed, include the default or latest installed node bin
        if let Some(nvm_bin) = find_default_nvm_bin(&home) {
            extra_paths.insert(0, nvm_bin);
        }

        for candidate in extra_paths {
            if candidate.exists() {
                let s = candidate.to_string_lossy().to_string();
                if !path_parts.iter().any(|p| p == &s) {
                    path_parts.insert(0, s);
                }
            }
        }
    }

    env_map.insert("PATH".to_string(), path_parts.join(":"));
    // Force color output for rich ANSI logs
    env_map.insert("FORCE_COLOR".to_string(), "1".to_string());
    env_map.insert("CLICOLOR_FORCE".to_string(), "1".to_string());
    env_map.insert("TERM".to_string(), "xterm-256color".to_string());
    env_map
}

fn find_default_nvm_bin(home: &Path) -> Option<PathBuf> {
    let nvm_dir = home.join(".nvm");
    let versions_dir = nvm_dir.join("versions/node");
    if !versions_dir.exists() {
        return None;
    }

    // Try reading ~/.nvm/alias/default first
    if let Ok(alias) = std::fs::read_to_string(nvm_dir.join("alias/default")) {
        let target = alias.trim();
        if let Some(found) = match_nvm_version(&versions_dir, target) {
            return Some(found);
        }
    }

    // Fallback to highest version directory
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&versions_dir)
        .ok()?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.join("bin/node").exists())
        .collect();
    dirs.sort();
    dirs.pop().map(|p| p.join("bin"))
}

fn match_nvm_version(versions_dir: &Path, requested: &str) -> Option<PathBuf> {
    let clean = requested.trim().trim_start_matches('v');
    if clean.is_empty() {
        return None;
    }
    let prefix = format!("v{clean}");
    let mut matches: Vec<PathBuf> = std::fs::read_dir(versions_dir)
        .ok()?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|name| name == prefix || name.starts_with(&format!("{prefix}.")))
                .unwrap_or(false)
                && p.join("bin/node").exists()
        })
        .collect();
    matches.sort();
    matches.pop().map(|p| p.join("bin"))
}

/// Build process environment for a specific project directory (respecting `.nvmrc` if present).
pub fn build_project_env(cwd: &Path, custom_env: &HashMap<String, String>) -> HashMap<String, String> {
    let mut env = get_base_shell_env().clone();

    if let Some(home) = dirs::home_dir() {
        let nvmrc = cwd.join(".nvmrc");
        if let Ok(ver) = std::fs::read_to_string(&nvmrc) {
            let versions_dir = home.join(".nvm/versions/node");
            if let Some(bin_dir) = match_nvm_version(&versions_dir, &ver) {
                let current_path = env.get("PATH").cloned().unwrap_or_default();
                env.insert(
                    "PATH".to_string(),
                    format!("{}:{}", bin_dir.to_string_lossy(), current_path),
                );
            }
        }
    }

    // Prepend local node_modules/.bin so local binaries work smoothly
    let local_bin = cwd.join("node_modules/.bin");
    if local_bin.exists() {
        let current_path = env.get("PATH").cloned().unwrap_or_default();
        env.insert(
            "PATH".to_string(),
            format!("{}:{}", local_bin.to_string_lossy(), current_path),
        );
    }

    for (k, v) in custom_env {
        if !k.trim().is_empty() {
            env.insert(k.trim().to_string(), v.clone());
        }
    }

    env
}

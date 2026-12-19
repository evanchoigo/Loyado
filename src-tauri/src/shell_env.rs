use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static BASE_SHELL_ENV: OnceLock<HashMap<String, String>> = OnceLock::new();

const ENV_START_MARKER: &str = "__LOYADO_ENV_START__";
const ENV_END_MARKER: &str = "__LOYADO_ENV_END__";

/// Resolve the user's macOS shell environment so GUI-launched Loyado
/// can find nvm / fnm / volta / mise / pnpm / bun / homebrew binaries reliably.
pub fn get_base_shell_env() -> &'static HashMap<String, String> {
    BASE_SHELL_ENV.get_or_init(resolve_shell_env_inner)
}

fn capture_shell_env_vars(shell: &str, interactive: bool) -> Option<HashMap<String, String>> {
    let script = format!(
        "printf '{ENV_START_MARKER}\\0'; env -0; printf '{ENV_END_MARKER}\\0'"
    );
    let mut cmd = Command::new(shell);
    if interactive {
        cmd.args(["-l", "-i", "-c", &script]);
    } else {
        cmd.args(["-l", "-c", &script]);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("TERM", "dumb");

    let mut child = cmd.spawn().ok()?;
    let deadline = Instant::now() + Duration::from_secs(3);

    loop {
        match child.try_wait() {
            Ok(Some(_status)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => return None,
        }
    }

    let output = child.wait_with_output().ok()?;
    parse_marked_env_output(&output.stdout)
}

fn parse_marked_env_output(stdout: &[u8]) -> Option<HashMap<String, String>> {
    let mut in_block = false;
    let mut parsed = HashMap::new();

    for entry in stdout.split(|b| *b == 0) {
        if let Ok(text) = std::str::from_utf8(entry) {
            if !in_block {
                if text == ENV_START_MARKER || text.ends_with(ENV_START_MARKER) {
                    in_block = true;
                }
                continue;
            }
            if text == ENV_END_MARKER {
                break;
            }
            if let Some((k, v)) = text.split_once('=') {
                if !k.is_empty() && !k.contains('\n') {
                    parsed.insert(k.to_string(), v.to_string());
                }
            }
        }
    }

    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

fn resolve_shell_env_inner() -> HashMap<String, String> {
    let mut env_map: HashMap<String, String> = std::env::vars().collect();

    let shell = env_map
        .get("SHELL")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/zsh".to_string());

    // Prefer login + interactive shell so ~/.zshrc / ~/.bashrc (nvm, fnm, mise, pnpm, volta)
    // are loaded just like the user's Terminal; fall back to non-interactive login shell.
    if let Some(captured) =
        capture_shell_env_vars(&shell, true).or_else(|| capture_shell_env_vars(&shell, false))
    {
        for (k, v) in captured {
            env_map.insert(k, v);
        }
    }

    // Preserve the user's shell PATH order first, then append common macOS Node/tool bin paths
    // as fallbacks so we never override the user's chosen Node version.
    let mut path_parts: Vec<String> = env_map
        .get("PATH")
        .map(|p| {
            p.split(':')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default();

    let mut fallback_paths: Vec<PathBuf> = Vec::new();
    if let Some(home) = dirs::home_dir() {
        if let Some(nvm_bin) = find_default_nvm_bin(&home) {
            fallback_paths.push(nvm_bin);
        }
        fallback_paths.extend([
            home.join("Library/pnpm"),
            home.join(".local/share/pnpm"),
            home.join(".pnpm-global/bin"),
            home.join(".bun/bin"),
            home.join(".volta/bin"),
            home.join(".fnm/current/bin"),
            home.join(".fnm"),
            home.join(".asdf/shims"),
            home.join(".local/share/mise/shims"),
            home.join(".local/bin"),
        ]);
    }
    fallback_paths.extend([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/opt/homebrew/sbin"),
        PathBuf::from("/usr/local/bin"),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
        PathBuf::from("/usr/sbin"),
        PathBuf::from("/sbin"),
    ]);

    for candidate in fallback_paths {
        if candidate.is_dir() {
            let s = candidate.to_string_lossy().to_string();
            if !path_parts.iter().any(|p| p == &s) {
                path_parts.push(s);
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

fn parse_semver_dir(path: &Path) -> Option<(u64, u64, u64)> {
    let name = path.file_name()?.to_str()?;
    let trimmed = name.strip_prefix('v').unwrap_or(name);
    let mut parts = trimmed.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|s| s.split('-').next())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    Some((major, minor, patch))
}

fn list_nvm_node_bins_desc(home: &Path) -> Vec<PathBuf> {
    let versions_dir = home.join(".nvm/versions/node");
    let Ok(entries) = std::fs::read_dir(&versions_dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.join("bin/node").exists())
        .collect();
    dirs.sort_by(|a, b| {
        let va = parse_semver_dir(a).unwrap_or((0, 0, 0));
        let vb = parse_semver_dir(b).unwrap_or((0, 0, 0));
        vb.cmp(&va)
    });
    dirs.into_iter().map(|p| p.join("bin")).collect()
}

fn resolve_nvm_alias(nvm_dir: &Path, alias: &str, depth: usize) -> Option<String> {
    if depth > 6 {
        return None;
    }
    let clean = alias.trim();
    if clean.is_empty() {
        return None;
    }
    if clean.eq_ignore_ascii_case("node") || clean.eq_ignore_ascii_case("stable") {
        return Some("node".to_string());
    }
    let alias_file = nvm_dir.join("alias").join(clean);
    if alias_file.is_file() {
        if let Ok(next) = std::fs::read_to_string(&alias_file) {
            return resolve_nvm_alias(nvm_dir, &next, depth + 1);
        }
    }
    Some(clean.to_string())
}

fn find_default_nvm_bin(home: &Path) -> Option<PathBuf> {
    let nvm_dir = home.join(".nvm");
    let versions_dir = nvm_dir.join("versions/node");
    if !versions_dir.exists() {
        return None;
    }

    if let Ok(alias) = std::fs::read_to_string(nvm_dir.join("alias/default")) {
        if let Some(resolved) = resolve_nvm_alias(&nvm_dir, &alias, 0) {
            if resolved != "node" {
                if let Some(found) = match_nvm_version(&versions_dir, &resolved) {
                    return Some(found);
                }
            }
        }
    }

    list_nvm_node_bins_desc(home).into_iter().next()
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
    matches.sort_by(|a, b| {
        let va = parse_semver_dir(a).unwrap_or((0, 0, 0));
        let vb = parse_semver_dir(b).unwrap_or((0, 0, 0));
        vb.cmp(&va)
    });
    matches.into_iter().next().map(|p| p.join("bin"))
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    meta.is_file() && (meta.permissions().mode() & 0o111 != 0)
}

fn find_in_path_str(program: &str, path_str: &str) -> Option<PathBuf> {
    for dir in path_str.split(':').filter(|s| !s.is_empty()) {
        let candidate = Path::new(dir).join(program);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn extra_tool_search_dirs() -> Vec<PathBuf> {
    let mut dirs_to_check = Vec::new();
    if let Some(home) = dirs::home_dir() {
        // Scan all installed nvm Node versions (newest first) in case pnpm/yarn
        // is installed globally under another Node version (e.g. v22 while default is v24).
        dirs_to_check.extend(list_nvm_node_bins_desc(&home));

        // Also check fnm / mise installed node bins if present
        for root in [
            home.join(".fnm/node-versions"),
            home.join("Library/Application Support/fnm/node-versions"),
        ] {
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let bin = entry.path().join("installation/bin");
                    if bin.is_dir() {
                        dirs_to_check.push(bin);
                    }
                }
            }
        }

        dirs_to_check.extend([
            home.join("Library/pnpm"),
            home.join(".local/share/pnpm"),
            home.join(".pnpm-global/bin"),
            home.join(".bun/bin"),
            home.join(".volta/bin"),
            home.join(".asdf/shims"),
            home.join(".local/share/mise/shims"),
            home.join(".local/bin"),
        ]);
    }
    dirs_to_check.extend([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]);
    dirs_to_check
}

/// Resolve a bare executable name (e.g. `pnpm`, `yarn`, `bun`, `npm`) to an absolute path
/// using `env_map["PATH"]` first, and falling back to scanning installed Node version manager
/// bins (nvm/fnm/pnpm/volta/homebrew). When found via fallback, its parent bin directory is
/// prepended to `env_map["PATH"]` so child scripts inherit the matching toolchain.
pub fn resolve_executable(program: &str, env_map: &mut HashMap<String, String>) -> PathBuf {
    let prog_path = Path::new(program);
    if program.contains('/') || prog_path.is_absolute() {
        return prog_path.to_path_buf();
    }

    if let Some(path_str) = env_map.get("PATH") {
        if let Some(found) = find_in_path_str(program, path_str) {
            return found;
        }
    }

    for dir in extra_tool_search_dirs() {
        let candidate = dir.join(program);
        if is_executable_file(&candidate) {
            let dir_str = dir.to_string_lossy().to_string();
            let current_path = env_map.get("PATH").cloned().unwrap_or_default();
            if !current_path.split(':').any(|p| p == dir_str) {
                let updated = if current_path.is_empty() {
                    dir_str
                } else {
                    format!("{dir_str}:{current_path}")
                };
                env_map.insert("PATH".to_string(), updated);
            }
            return candidate;
        }
    }

    prog_path.to_path_buf()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_semver_dir_orders_numerically() {
        let v9 = parse_semver_dir(Path::new("/tmp/v9.11.2")).unwrap();
        let v22 = parse_semver_dir(Path::new("/tmp/v22.12.0")).unwrap();
        let v24 = parse_semver_dir(Path::new("/tmp/v24.19.0")).unwrap();
        assert!(v24 > v22);
        assert!(v22 > v9);
    }

    #[test]
    fn test_parse_marked_env_output_ignores_shell_banners() {
        let raw = format!(
            "Welcome to zsh!\n{ENV_START_MARKER}\0PATH=/usr/local/bin:/usr/bin\0HOME=/tmp/home\0{ENV_END_MARKER}\0bye"
        );
        let parsed = parse_marked_env_output(raw.as_bytes()).unwrap();
        assert_eq!(
            parsed.get("PATH").map(String::as_str),
            Some("/usr/local/bin:/usr/bin")
        );
        assert_eq!(parsed.get("HOME").map(String::as_str), Some("/tmp/home"));
        assert!(!parsed.contains_key("Welcome to zsh!"));
    }

    #[test]
    fn test_resolve_executable_finds_binary_in_env_path() {
        let mut env_map = HashMap::new();
        env_map.insert("PATH".to_string(), "/bin:/usr/bin".to_string());
        let resolved = resolve_executable("sh", &mut env_map);
        assert!(resolved.is_absolute());
        assert!(resolved.ends_with("sh"));
    }
}

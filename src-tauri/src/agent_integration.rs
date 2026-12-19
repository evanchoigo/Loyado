use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentTargetStatus {
    pub id: String,
    pub name: String,
    pub description: String,
    pub detected: bool,
    pub mcp_path: Option<String>,
    pub mcp_installed: bool,
    pub skill_path: String,
    pub skill_installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentIntegrationSummary {
    pub binary_path: String,
    pub mcp_json_snippet: String,
    pub skill_markdown: String,
    pub targets: Vec<AgentTargetStatus>,
}

/// Prefer `/Applications/Loyado.app/Contents/MacOS/loyado` when installed there;
/// otherwise fall back to the running executable path.
pub fn resolve_loyado_binary_path() -> String {
    let app_bin = PathBuf::from("/Applications/Loyado.app/Contents/MacOS/loyado");
    if app_bin.exists() {
        return app_bin.to_string_lossy().to_string();
    }
    if let Ok(exe) = std::env::current_exe() {
        return exe.to_string_lossy().to_string();
    }
    app_bin.to_string_lossy().to_string()
}

pub fn build_mcp_json_snippet(bin_path: &str) -> String {
    let snippet = json!({
        "mcpServers": {
            "loyado": {
                "command": bin_path,
                "args": ["--mcp"]
            }
        }
    });
    serde_json::to_string_pretty(&snippet).unwrap_or_default()
}

pub fn build_skill_markdown(bin_path: &str) -> String {
    format!(
        r#"---
name: loyado
description: >-
  Register, start, stop, restart, and inspect local Node.js web apps in Loyado
  with zero-config automatic http://<app-name>.localhost subdomain routing.
  Use when the user asks to add a project to Loyado, host/start a local web app
  with a custom .localhost domain, check running local apps, or inspect app logs.
---

# Loyado Local Web App Manager

Loyado manages local Node.js web apps and automatically routes them to `http://<slug>.localhost` (no port numbers required when macOS port-80 forwarding is enabled).

## Preferred Method: Loyado MCP Tools

When the `loyado` MCP server is available, use its tools directly:

1. **Zero-config add & start** (most common):
   - Call `loyado_add_app` with `{{ "cwd": "<absolute-project-path>", "start": true }}`.
   - Only `cwd` is required. Loyado auto-detects `name`, subdomain `slug`, `packageManager` (`pnpm`/`bun`/`yarn`/`npm`), `framework`, and dev `script` from `package.json`, deduplicates conflicting slugs, allocates a free port, and returns the accessible `url`.
   - Pass optional `slug`, `name`, `script`, `fixedPort` + `portMode: "fixed"`, `extraArgs`, or `env` only if the user specifically requests them.
2. **List apps & check status**:
   - Call `loyado_list_apps` to inspect all registered apps, their running state, URLs, and ports.
3. **Lifecycle control**:
   - Call `loyado_start_app`, `loyado_stop_app`, `loyado_restart_app`, or `loyado_remove_app` with `{{ "target": "<slug-or-id>" }}`.
4. **Diagnose startup/runtime errors**:
   - Call `loyado_get_logs` with `{{ "target": "<slug-or-id>", "tail": 80 }}` to read clean ANSI-stripped logs.

## Fallback Method: Loyado CLI

If MCP tools are not connected in the current session, invoke the Loyado binary directly (all commands output JSON):

```bash
# Zero-config add and start current project
"{bin_path}" --cli add /absolute/path/to/project

# Optional flags: --slug <name> --script <dev> --port <3000> --no-start
"{bin_path}" --cli add /absolute/path/to/project --slug my-app

# List / start / stop / restart / logs / remove
"{bin_path}" --cli list
"{bin_path}" --cli start my-app
"{bin_path}" --cli stop my-app
"{bin_path}" --cli restart my-app
"{bin_path}" --cli logs my-app --tail 80
"{bin_path}" --cli remove my-app
```

## Validation

After adding or starting an app, confirm that the returned JSON contains `"ok": true` and report the live `url` (e.g. `http://<slug>.localhost`) and detected port back to the user. If the status is `"error"`, fetch logs via `loyado_get_logs` before reporting the failure.
"#
    )
}

struct TargetDef {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    detect_dir: PathBuf,
    mcp_path: Option<PathBuf>,
    skill_path: PathBuf,
}

fn target_defs() -> Result<Vec<TargetDef>, String> {
    let home = dirs::home_dir().ok_or_else(|| "无法定位用户主目录".to_string())?;
    Ok(vec![
        TargetDef {
            id: "antigravity",
            name: "Antigravity",
            description: "写入全局 MCP Server 配置与 loyado Skill，所有工作区立即可用",
            detect_dir: home.join(".gemini"),
            mcp_path: Some(home.join(".gemini/config/mcp_config.json")),
            skill_path: home.join(".gemini/config/skills/loyado/SKILL.md"),
        },
        TargetDef {
            id: "cursor",
            name: "Cursor",
            description: "写入 ~/.cursor/mcp.json 与 Cursor 全局 Skill",
            detect_dir: home.join(".cursor"),
            mcp_path: Some(home.join(".cursor/mcp.json")),
            skill_path: home.join(".cursor/skills/loyado/SKILL.md"),
        },
        TargetDef {
            id: "claude-code",
            name: "Claude Code",
            description: "写入 ~/.claude.json MCP 配置与 ~/.claude/skills/loyado Skill",
            detect_dir: home.join(".claude"),
            mcp_path: Some(home.join(".claude.json")),
            skill_path: home.join(".claude/skills/loyado/SKILL.md"),
        },
        TargetDef {
            id: "codex",
            name: "Codex",
            description: "写入 ~/.codex/skills/loyado Skill（内置 CLI 零配置调用）",
            detect_dir: home.join(".codex"),
            mcp_path: None,
            skill_path: home.join(".codex/skills/loyado/SKILL.md"),
        },
    ])
}

fn is_mcp_configured(path: &Path) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    val.get("mcpServers")
        .and_then(|s| s.as_object())
        .map(|m| m.contains_key("loyado"))
        .unwrap_or(false)
}

fn atomic_write(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败 ({}): {e}", parent.display()))?;
    }
    let tmp = path.with_extension("loyado.tmp");
    fs::write(&tmp, content).map_err(|e| format!("写入文件失败 ({}): {e}", path.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("保存文件失败 ({}): {e}", path.display()))?;
    Ok(())
}

fn merge_mcp_entry(path: &Path, bin_path: &str) -> Result<(), String> {
    let mut root: Map<String, Value> = if path.exists() {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("读取现有 MCP 配置失败 ({}): {e}", path.display()))?;
        if raw.trim().is_empty() {
            Map::new()
        } else {
            serde_json::from_str::<Value>(&raw)
                .map_err(|e| format!("解析现有 JSON 失败 ({}): {e}", path.display()))?
                .as_object()
                .cloned()
                .ok_or_else(|| format!("{} 顶层不是 JSON 对象", path.display()))?
        }
    } else {
        Map::new()
    };

    let servers_val = root
        .entry("mcpServers".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    let servers = servers_val
        .as_object_mut()
        .ok_or_else(|| format!("{} 中的 mcpServers 不是对象", path.display()))?;

    servers.insert(
        "loyado".to_string(),
        json!({
            "command": bin_path,
            "args": ["--mcp"]
        }),
    );

    let pretty = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("序列化 JSON 失败: {e}"))?;
    atomic_write(path, &(pretty + "\n"))
}

fn remove_mcp_entry(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("读取 MCP 配置失败 ({}): {e}", path.display()))?;
    let Ok(mut val) = serde_json::from_str::<Value>(&raw) else {
        return Ok(());
    };
    if let Some(servers) = val.get_mut("mcpServers").and_then(|s| s.as_object_mut()) {
        servers.remove("loyado");
        let pretty = serde_json::to_string_pretty(&val)
            .map_err(|e| format!("序列化 JSON 失败: {e}"))?;
        atomic_write(path, &(pretty + "\n"))?;
    }
    Ok(())
}

pub fn get_agent_integration_summary() -> Result<AgentIntegrationSummary, String> {
    let bin = resolve_loyado_binary_path();
    let defs = target_defs()?;
    let targets = defs
        .into_iter()
        .map(|d| {
            let mcp_installed = d
                .mcp_path
                .as_deref()
                .map(is_mcp_configured)
                .unwrap_or(false);
            let skill_installed = d.skill_path.exists();
            let detected = d.detect_dir.exists()
                || d.mcp_path.as_deref().map(|p| p.exists()).unwrap_or(false);
            AgentTargetStatus {
                id: d.id.to_string(),
                name: d.name.to_string(),
                description: d.description.to_string(),
                detected,
                mcp_path: d.mcp_path.map(|p| p.to_string_lossy().to_string()),
                mcp_installed,
                skill_path: d.skill_path.to_string_lossy().to_string(),
                skill_installed,
            }
        })
        .collect();

    Ok(AgentIntegrationSummary {
        mcp_json_snippet: build_mcp_json_snippet(&bin),
        skill_markdown: build_skill_markdown(&bin),
        binary_path: bin,
        targets,
    })
}

pub fn install_agent_integration(target_id: &str) -> Result<AgentIntegrationSummary, String> {
    let bin = resolve_loyado_binary_path();
    let defs = target_defs()?;
    let target = defs
        .into_iter()
        .find(|d| d.id == target_id)
        .ok_or_else(|| format!("不支持的 AI Agent 目标: {target_id}"))?;

    if let Some(mcp_path) = target.mcp_path.as_deref() {
        merge_mcp_entry(mcp_path, &bin)?;
    }

    let skill_md = build_skill_markdown(&bin);
    atomic_write(&target.skill_path, &skill_md)?;

    get_agent_integration_summary()
}

pub fn uninstall_agent_integration(target_id: &str) -> Result<AgentIntegrationSummary, String> {
    let defs = target_defs()?;
    let target = defs
        .into_iter()
        .find(|d| d.id == target_id)
        .ok_or_else(|| format!("不支持的 AI Agent 目标: {target_id}"))?;

    if let Some(mcp_path) = target.mcp_path.as_deref() {
        remove_mcp_entry(mcp_path)?;
    }

    if target.skill_path.exists() {
        let _ = fs::remove_file(&target.skill_path);
        if let Some(dir) = target.skill_path.parent() {
            let _ = fs::remove_dir(dir);
        }
    }

    get_agent_integration_summary()
}

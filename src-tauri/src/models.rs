use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PackageManager {
    Pnpm,
    Npm,
    Yarn,
    Bun,
    Custom,
}

impl PackageManager {
    pub fn as_str(&self) -> &'static str {
        match self {
            PackageManager::Pnpm => "pnpm",
            PackageManager::Npm => "npm",
            PackageManager::Yarn => "yarn",
            PackageManager::Bun => "bun",
            PackageManager::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PortMode {
    Auto,
    Fixed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AppStatus {
    Stopped,
    Starting,
    Running,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub cwd: String,
    pub package_manager: PackageManager,
    pub script: Option<String>,
    pub custom_command: Option<String>,
    pub framework: Option<String>,
    pub port_mode: PortMode,
    pub fixed_port: Option<u16>,
    #[serde(default)]
    pub extra_args: String,
    #[serde(default)]
    pub env: HashMap<String, String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInput {
    pub id: Option<String>,
    pub name: String,
    pub slug: String,
    pub cwd: String,
    pub package_manager: PackageManager,
    pub script: Option<String>,
    pub custom_command: Option<String>,
    pub framework: Option<String>,
    pub port_mode: PortMode,
    pub fixed_port: Option<u16>,
    #[serde(default)]
    pub extra_args: String,
    #[serde(default)]
    pub env: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRuntime {
    pub app_id: String,
    pub status: AppStatus,
    pub pid: Option<u32>,
    pub assigned_port: Option<u16>,
    pub detected_port: Option<u16>,
    pub active_port: Option<u16>,
    pub started_at: Option<i64>,
    pub exit_code: Option<i32>,
    pub last_error: Option<String>,
}

impl AppRuntime {
    pub fn stopped(app_id: String) -> Self {
        Self {
            app_id,
            status: AppStatus::Stopped,
            pid: None,
            assigned_port: None,
            detected_port: None,
            active_port: None,
            started_at: None,
            exit_code: None,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: u64,
    pub app_id: String,
    pub timestamp: i64,
    pub stream: String, // "stdout" | "stderr" | "system"
    pub text: String,
}

fn default_language() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub proxy_port: u16,
    pub preferred_editor: String,
    pub preferred_terminal: String,
    pub theme: ThemeMode,
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            proxy_port: 18080,
            preferred_editor: "auto".to_string(),
            preferred_terminal: "Terminal".to_string(),
            theme: ThemeMode::System,
            language: default_language(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredData {
    #[serde(default)]
    pub apps: Vec<AppConfig>,
    #[serde(default)]
    pub settings: AppSettings,
}

impl Default for StoredData {
    fn default() -> Self {
        Self {
            apps: Vec::new(),
            settings: AppSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedScript {
    pub name: String,
    pub command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedProject {
    pub cwd: String,
    pub name: String,
    pub suggested_slug: String,
    pub has_package_json: bool,
    pub package_manager: PackageManager,
    pub framework: Option<String>,
    pub scripts: Vec<DetectedScript>,
    pub recommended_script: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Port80Status {
    pub enabled: bool,
    pub anchor_installed: bool,
    pub pf_conf_configured: bool,
    pub launch_daemon_installed: bool,
    pub proxy_port: u16,
    pub active_rules: String,
    pub install_script: String,
    pub uninstall_script: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorOption {
    pub id: String,
    pub name: String,
    pub app_name: String,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub apps: Vec<AppConfig>,
    pub runtimes: HashMap<String, AppRuntime>,
    pub settings: AppSettings,
    pub proxy_bound_port: u16,
    pub port80_enabled: bool,
}

/// Normalize an arbitrary project name into a valid RFC 1123 subdomain label.
pub fn normalize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_hyphen = false;
    for ch in raw.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_hyphen = false;
        } else if !prev_hyphen && !out.is_empty() {
            out.push('-');
            prev_hyphen = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    let truncated: String = trimmed.chars().take(63).collect();
    let final_slug = truncated.trim_end_matches('-').to_string();
    if final_slug.is_empty() {
        "app".to_string()
    } else {
        final_slug
    }
}

pub fn validate_slug(slug: &str) -> Result<(), String> {
    if slug.is_empty() {
        return Err("路由名不能为空".to_string());
    }
    if slug.len() > 63 {
        return Err("路由名长度不能超过 63 个字符".to_string());
    }
    if slug.starts_with('-') || slug.ends_with('-') {
        return Err("路由名不能以连字符开头或结尾".to_string());
    }
    if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("路由名仅支持小写字母、数字和连字符 (-)".to_string());
    }
    if slug == "localhost" {
        return Err("路由名不能为保留字 localhost".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_slug() {
        assert_eq!(normalize_slug("@acme/My Web App!"), "acme-my-web-app");
        assert_eq!(normalize_slug("  Vite_Dashboard 2 "), "vite-dashboard-2");
        assert_eq!(normalize_slug("---"), "app");
    }

    #[test]
    fn test_validate_slug() {
        assert!(validate_slug("my-app-1").is_ok());
        assert!(validate_slug("MyApp").is_err());
        assert!(validate_slug("-bad").is_err());
        assert!(validate_slug("bad-").is_err());
        assert!(validate_slug("localhost").is_err());
    }
}

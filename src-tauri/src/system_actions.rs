use crate::models::EditorOption;
use std::path::Path;
use std::process::Command;

fn mac_app_installed(app_name: &str) -> bool {
    let sys_path = format!("/Applications/{app_name}.app");
    if Path::new(&sys_path).exists() {
        return true;
    }
    if let Some(home) = dirs::home_dir() {
        if home
            .join("Applications")
            .join(format!("{app_name}.app"))
            .exists()
        {
            return true;
        }
    }
    false
}

pub fn list_editors() -> Vec<EditorOption> {
    let candidates = [
        ("antigravity", "Antigravity", "Antigravity"),
        ("cursor", "Cursor", "Cursor"),
        ("vscode", "Visual Studio Code", "Visual Studio Code"),
        ("zed", "Zed", "Zed"),
        ("webstorm", "WebStorm", "WebStorm"),
        ("sublime", "Sublime Text", "Sublime Text"),
        ("windsurf", "Windsurf", "Windsurf"),
    ];

    candidates
        .iter()
        .map(|(id, name, app_name)| EditorOption {
            id: (*id).to_string(),
            name: (*name).to_string(),
            app_name: (*app_name).to_string(),
            installed: mac_app_installed(app_name),
        })
        .collect()
}

pub fn list_terminals() -> Vec<EditorOption> {
    let candidates = [
        ("Terminal", "Terminal (系统终端)", "Terminal"),
        ("iTerm", "iTerm2", "iTerm"),
        ("Warp", "Warp", "Warp"),
        ("Ghostty", "Ghostty", "Ghostty"),
        ("Alacritty", "Alacritty", "Alacritty"),
    ];

    candidates
        .iter()
        .map(|(id, name, app_name)| {
            let installed = if *app_name == "Terminal" {
                true
            } else {
                mac_app_installed(app_name)
            };
            EditorOption {
                id: (*id).to_string(),
                name: (*name).to_string(),
                app_name: (*app_name).to_string(),
                installed,
            }
        })
        .collect()
}

pub fn open_url_in_browser(url: &str) -> Result<(), String> {
    Command::new("open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("无法打开浏览器: {e}"))?;
    Ok(())
}

pub fn open_in_finder(dir: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("目录不存在: {dir}"));
    }
    Command::new("open")
        .arg(dir)
        .spawn()
        .map_err(|e| format!("无法打开 Finder: {e}"))?;
    Ok(())
}

pub fn open_in_terminal(dir: &str, preferred_terminal: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("目录不存在: {dir}"));
    }
    let app = if preferred_terminal.trim().is_empty() {
        "Terminal"
    } else {
        preferred_terminal.trim()
    };
    Command::new("open")
        .args(["-a", app, dir])
        .spawn()
        .map_err(|e| format!("无法在 {app} 中打开目录: {e}"))?;
    Ok(())
}

pub fn open_in_editor(dir: &str, preferred_editor: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("目录不存在: {dir}"));
    }

    let editors = list_editors();
    let target_app = if preferred_editor == "auto" || preferred_editor.trim().is_empty() {
        editors
            .iter()
            .find(|e| e.installed)
            .map(|e| e.app_name.clone())
    } else {
        editors
            .iter()
            .find(|e| e.id == preferred_editor || e.app_name == preferred_editor)
            .map(|e| e.app_name.clone())
            .or_else(|| Some(preferred_editor.to_string()))
    };

    let Some(app_name) = target_app else {
        return open_in_finder(dir);
    };

    Command::new("open")
        .args(["-a", &app_name, dir])
        .spawn()
        .map_err(|e| format!("无法使用 {app_name} 打开目录: {e}"))?;
    Ok(())
}

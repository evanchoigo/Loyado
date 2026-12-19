use crate::models::{normalize_slug, DetectedProject, DetectedScript, PackageManager};
use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn inspect_project_dir(dir_str: &str) -> Result<DetectedProject, String> {
    let path = Path::new(dir_str);
    if !path.exists() || !path.is_dir() {
        return Err("所选路径不存在或不是文件夹".to_string());
    }

    let folder_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("my-app")
        .to_string();

    let pkg_path = path.join("package.json");
    let package_manager = detect_package_manager(path);

    if !pkg_path.exists() {
        return Ok(DetectedProject {
            cwd: dir_str.to_string(),
            name: folder_name.clone(),
            suggested_slug: normalize_slug(&folder_name),
            has_package_json: false,
            package_manager: PackageManager::Custom,
            framework: None,
            scripts: Vec::new(),
            recommended_script: None,
        });
    }

    let raw = fs::read_to_string(&pkg_path)
        .map_err(|e| format!("读取 package.json 失败: {e}"))?;
    let json: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("解析 package.json 失败: {e}"))?;

    let pkg_name = json
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| folder_name.clone());

    let display_name = pkg_name
        .split('/')
        .last()
        .unwrap_or(&pkg_name)
        .to_string();

    let mut scripts: Vec<DetectedScript> = Vec::new();
    if let Some(obj) = json.get("scripts").and_then(|v| v.as_object()) {
        for (k, v) in obj {
            if let Some(cmd) = v.as_str() {
                scripts.push(DetectedScript {
                    name: k.clone(),
                    command: cmd.to_string(),
                });
            }
        }
    }

    // Sort scripts putting common dev/start scripts first
    let priority = |name: &str| -> usize {
        match name {
            "dev" => 0,
            "start" => 1,
            "serve" => 2,
            "preview" => 3,
            "start:dev" => 4,
            "develop" => 5,
            _ => 100,
        }
    };
    scripts.sort_by(|a, b| {
        priority(&a.name)
            .cmp(&priority(&b.name))
            .then_with(|| a.name.cmp(&b.name))
    });

    let recommended_script = scripts
        .iter()
        .find(|s| matches!(s.name.as_str(), "dev" | "start" | "serve" | "start:dev" | "develop" | "preview"))
        .or_else(|| scripts.first())
        .map(|s| s.name.clone());

    let framework = detect_framework(&json, &scripts);

    Ok(DetectedProject {
        cwd: dir_str.to_string(),
        name: display_name.clone(),
        suggested_slug: normalize_slug(&display_name),
        has_package_json: true,
        package_manager,
        framework,
        scripts,
        recommended_script,
    })
}

fn detect_package_manager(dir: &Path) -> PackageManager {
    if dir.join("pnpm-lock.yaml").exists() {
        PackageManager::Pnpm
    } else if dir.join("bun.lock").exists() || dir.join("bun.lockb").exists() {
        PackageManager::Bun
    } else if dir.join("yarn.lock").exists() {
        PackageManager::Yarn
    } else {
        PackageManager::Npm
    }
}

fn has_dep(json: &Value, dep: &str) -> bool {
    for section in ["dependencies", "devDependencies"] {
        if json
            .get(section)
            .and_then(|v| v.as_object())
            .map(|m| m.contains_key(dep))
            .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

fn detect_framework(json: &Value, scripts: &[DetectedScript]) -> Option<String> {
    if has_dep(json, "next") {
        return Some("Next.js".to_string());
    }
    if has_dep(json, "nuxt") || has_dep(json, "nuxt3") {
        return Some("Nuxt".to_string());
    }
    if has_dep(json, "@sveltejs/kit") {
        return Some("SvelteKit".to_string());
    }
    if has_dep(json, "astro") {
        return Some("Astro".to_string());
    }
    if has_dep(json, "@remix-run/dev") || has_dep(json, "react-router") {
        return Some("Remix".to_string());
    }
    if has_dep(json, "vite") || scripts.iter().any(|s| s.command.contains("vite")) {
        return Some("Vite".to_string());
    }
    if has_dep(json, "@nestjs/core") {
        return Some("NestJS".to_string());
    }
    if has_dep(json, "express") {
        return Some("Express".to_string());
    }
    if has_dep(json, "fastify") {
        return Some("Fastify".to_string());
    }
    if has_dep(json, "hono") {
        return Some("Hono".to_string());
    }
    Some("Node.js".to_string())
}

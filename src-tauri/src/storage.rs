use crate::models::StoredData;
use std::fs;
use std::path::PathBuf;

pub fn config_file_path() -> Result<PathBuf, String> {
    let base = dirs::data_dir()
        .or_else(dirs::home_dir)
        .ok_or_else(|| "无法定位应用数据目录".to_string())?;
    let dir = base.join("dev.loyado.manager");
    if !dir.exists() {
        fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    Ok(dir.join("config.json"))
}

pub fn load_stored_data() -> StoredData {
    let Ok(path) = config_file_path() else {
        return StoredData::default();
    };
    if !path.exists() {
        // Seamless one-time migration from legacy pre-rename config directories if present
        if let Some(base) = dirs::data_dir().or_else(dirs::home_dir) {
            for legacy_dir in ["dev.shelvane.manager", "dev.shelva.manager"] {
                let legacy = base.join(legacy_dir).join("config.json");
                if legacy.exists() {
                    if let Ok(raw) = fs::read_to_string(&legacy) {
                        if let Ok(parsed) = serde_json::from_str::<StoredData>(&raw) {
                            let _ = save_stored_data(&parsed);
                            return parsed;
                        }
                    }
                }
            }
        }
        return StoredData::default();
    }
    match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str::<StoredData>(&raw).unwrap_or_default(),
        Err(_) => StoredData::default(),
    }
}

pub fn save_stored_data(data: &StoredData) -> Result<(), String> {
    let path = config_file_path()?;
    let tmp_path = path.with_extension("json.tmp");
    let json =
        serde_json::to_string_pretty(data).map_err(|e| format!("序列化配置失败: {e}"))?;
    fs::write(&tmp_path, json).map_err(|e| format!("写入临时配置失败: {e}"))?;
    fs::rename(&tmp_path, &path).map_err(|e| format!("保存配置文件失败: {e}"))?;
    Ok(())
}

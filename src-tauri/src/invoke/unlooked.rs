use tauri::AppHandle;

use crate::utils::crypto::FileAPI::read_json_resource;

#[tauri::command]
pub fn is_unlooked(app: AppHandle, id: u64) -> Result<bool, String> {
    let config = read_json_resource(&app, "config/user.json")?;

    let used_save = config
        .get("usedSave")
        .and_then(|v| v.as_str())
        .ok_or("config.usedSave is missing or invalid")?;

    let save_path = format!("saves/{}", used_save);
    let save = read_json_resource(&app, &save_path)?;

    let unlooked_level = save
        .get("unlookedLevel")
        .and_then(|v| v.as_array())
        .ok_or("save.unlookedLevel is missing or invalid")?;

    Ok(unlooked_level.iter().any(|v| v.as_u64() == Some(id)))
}
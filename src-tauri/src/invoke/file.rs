use serde_json::Value;
use tauri::{ipc::Response, AppHandle};

use crate::utils::{crypto::FileAPI, rjs};

#[tauri::command(rename_all = "camelCase")]
pub fn read(app: AppHandle, path: String, requires_decrypt: bool) -> Result<Response, String> {
    FileAPI::read_resource(&app, &path, requires_decrypt).map(Response::new)
}

/// Read a plaintext JSON resource from app_data_dir.
#[tauri::command(rename_all = "camelCase")]
pub fn read_json(app: AppHandle, path: String) -> Result<Value, String> {
    FileAPI::read_json_resource(&app, &path)
}

/// Write plaintext bytes into app_data_dir.
#[tauri::command(rename_all = "camelCase")]
pub fn write(app: AppHandle, path: String, data: Vec<u8>) -> Result<(), String> {
    FileAPI::write_resource(&app, &path, &data)
}

/// Serialize and write a JSON value as plaintext into app_data_dir.
#[tauri::command(rename_all = "camelCase")]
pub fn write_json(app: AppHandle, path: String, data: Value) -> Result<(), String> {
    FileAPI::write_json_resource(&app, &path, &data)
}

#[tauri::command(rename_all = "camelCase")]
pub fn read_rjs(app: AppHandle, path: String, json_decrypt: bool) -> Result<String, String> {
    rjs::parse_resource_json(&app, &path, json_decrypt)
}

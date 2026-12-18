use std::{
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::Value;
use tauri::{AppHandle, Manager, Runtime};

use super::decrypt;
#[cfg(target_os = "android")]
use super::android_assets;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);
#[cfg(target_os = "android")]
const INIT_LIST_PATH: &str = "config/init.res.list.json";
#[cfg(target_os = "android")]
const INIT_MARKER_PATH: &str = "config/user.json";

fn validate_relative_path(relative_path: &str) -> Result<PathBuf, String> {
    let relative = Path::new(relative_path);
    if relative.as_os_str().is_empty()
        || relative.is_absolute()
        || relative.components().any(|component| {
            !matches!(component, Component::Normal(_))
        })
    {
        return Err(format!(
            "resource path must be a non-empty normal relative path: '{relative_path}'"
        ));
    }
    Ok(relative.to_path_buf())
}

fn reject_symlink_components(root: &Path, relative: &Path) -> Result<(), String> {
    let mut current = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err("resource path contains an invalid component".into());
        };
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!("symbolic links are not allowed: '{}'", current.display()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!("cannot inspect '{}': {error}", current.display()));
            }
        }
    }
    Ok(())
}

/// 资源读写根目录。
///
/// 打包资源能被原地修改的平台（桌面端）直接使用资源目录，不做解包拷贝；
/// 安卓的 APK 资源只读，必须先把资源解包到应用数据目录再读写。
#[cfg(not(target_os = "android"))]
fn data_root<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    app.path()
        .resource_dir()
        .map_err(|e| format!("cannot resolve packaged resource directory: {e}"))
}

#[cfg(target_os = "android")]
fn data_root<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("cannot resolve application data directory: {e}"))
}

fn resolve_data_path<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
) -> Result<(PathBuf, PathBuf), String> {
    let relative = validate_relative_path(relative_path)?;
    let root = data_root(app)?;
    let path = root.join(&relative);
    reject_symlink_components(&root, &relative)?;
    Ok((root, path))
}

fn ensure_existing_path_inside(root: &Path, path: &Path) -> Result<(), String> {
    let canonical_root = fs::canonicalize(root)
        .map_err(|e| format!("cannot resolve data directory '{}': {e}", root.display()))?;
    let canonical_path = fs::canonicalize(path)
        .map_err(|e| format!("cannot resolve resource path '{}': {e}", path.display()))?;
    if !canonical_path.starts_with(&canonical_root) {
        return Err("resource path escapes the application data directory".into());
    }
    Ok(())
}

pub fn read_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
    should_decrypt: bool,
) -> Result<Vec<u8>, String> {
    let (root, path) = resolve_data_path(app, relative_path)?;
    ensure_existing_path_inside(&root, &path)?;
    let bytes = fs::read(&path)
        .map_err(|e| format!("cannot read resource '{}': {e}", path.display()))?;
    if should_decrypt {
        decrypt::decrypt(&bytes)
    } else {
        Ok(bytes)
    }
}

pub fn read_json_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
) -> Result<Value, String> {
    let bytes = read_resource(app, relative_path, false)?;
    serde_json::from_slice(&bytes)
        .map_err(|e| format!("JSON resource '{}' is invalid: {e}", relative_path))
}

pub fn write_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
    data: &[u8],
) -> Result<(), String> {
    let (root, path) = resolve_data_path(app, relative_path)?;
    fs::create_dir_all(&root)
        .map_err(|e| format!("cannot create data directory '{}': {e}", root.display()))?;
    let parent = path
        .parent()
        .ok_or_else(|| "resource path has no parent directory".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("cannot create resource directory '{}': {e}", parent.display()))?;
    let relative = path.strip_prefix(&root)
        .map_err(|_| "resource path escapes the application data directory".to_string())?;
    reject_symlink_components(&root, relative)?;
    ensure_existing_path_inside(&root, parent)?;

    let name = path.file_name()
        .ok_or_else(|| "resource path has no file name".to_string())?
        .to_string_lossy();
    let id = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_path = parent.join(format!(".{name}.vlg-tmp-{}-{id}", std::process::id()));

    let result = (|| -> Result<(), String> {
        let mut file = fs::OpenOptions::new()
            .write(true).create_new(true).open(&temp_path)
            .map_err(|e| format!("cannot create temporary resource file: {e}"))?;
        file.write_all(data)
            .map_err(|e| format!("cannot write resource '{}': {e}", path.display()))?;
        file.sync_all()
            .map_err(|e| format!("cannot flush resource '{}': {e}", path.display()))?;
        drop(file);

        #[cfg(windows)]
        if path.exists() {
            fs::remove_file(&path)
                .map_err(|e| format!("cannot replace resource '{}': {e}", path.display()))?;
        }
        fs::rename(&temp_path, &path)
            .map_err(|e| format!("cannot commit resource '{}': {e}", path.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

pub fn write_json_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
    data: &Value,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(data)
        .map_err(|e| format!("cannot serialize JSON resource '{}': {e}", relative_path))?;
    write_resource(app, relative_path, &bytes)
}

/// 桌面端打包资源可原地修改，直接使用，不做任何拷贝。
#[cfg(not(target_os = "android"))]
pub fn initialize_resources<R: Runtime>(_app: &AppHandle<R>) -> Result<(), String> {
    Ok(())
}

/// 安卓的 APK 资源只读，首次启动时解包到应用数据目录。
#[cfg(target_os = "android")]
pub fn initialize_resources<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let data_root = app.path().app_data_dir()
        .map_err(|e| format!("cannot resolve application data directory: {e}"))?;
    let marker = data_root.join(INIT_MARKER_PATH);

    // 只有全部文件都复制成功才会写入该标记，避免半成品被当成初始化完成。
    match fs::symlink_metadata(&marker) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => return Ok(()),
        Ok(_) => return Err(format!("initialization marker exists but is not a regular file: '{}'", marker.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect initialization marker '{}': {error}", marker.display())),
    }

    let entries = read_init_list()?;

    fs::create_dir_all(&data_root)
        .map_err(|e| format!("cannot create application data directory '{}': {e}", data_root.display()))?;

    for entry in entries {
        let relative = validate_init_entry(&entry)?;
        if relative == Path::new(INIT_MARKER_PATH) {
            continue;
        }
        copy_asset_entry(&data_root, &relative)?;
    }

    let marker_parent = marker.parent()
        .ok_or_else(|| "cannot resolve initialization marker directory".to_string())?;
    fs::create_dir_all(marker_parent)
        .map_err(|e| format!("cannot create initialization marker directory: {e}"))?;
    let mut marker_file = fs::OpenOptions::new().write(true).create_new(true).open(&marker)
        .map_err(|e| format!("cannot create initialization marker '{}': {e}", marker.display()))?;
    if let Err(error) = marker_file.write_all(b"{}")
        .and_then(|_| marker_file.sync_all())
    {
        drop(marker_file);
        let _ = fs::remove_file(&marker);
        return Err(format!("cannot finalize initialization marker '{}': {error}", marker.display()));
    }
    Ok(())
}

#[cfg(target_os = "android")]
fn validate_init_entry(value: &str) -> Result<PathBuf, String> {
    validate_relative_path(value).map_err(|_| {
        format!("invalid path '{value}' in {INIT_LIST_PATH}; only relative paths without '.' or '..' are allowed")
    })
}

#[cfg(target_os = "android")]
fn read_init_list() -> Result<Vec<String>, String> {
    let list_bytes = android_assets::read(Path::new(INIT_LIST_PATH))
        .map_err(|e| format!("cannot read packaged resource initialization list '{INIT_LIST_PATH}': {e}"))?;
    serde_json::from_slice(&list_bytes)
        .map_err(|e| format!("packaged resource initialization list '{INIT_LIST_PATH}' is invalid JSON: {e}"))
}

/// 安卓上 APK 资源没有磁盘路径，只能通过 `AssetManager` 逐项展开并复制。
#[cfg(target_os = "android")]
fn copy_asset_entry(data_root: &Path, relative: &Path) -> Result<(), String> {
    let destination = data_root.join(relative);
    reject_symlink_components(data_root, relative)?;

    let children = android_assets::list(relative)
        .map_err(|e| format!("cannot list packaged resource '{}': {e}", relative.display()))?;
    if !children.is_empty() {
        match fs::symlink_metadata(&destination) {
            Ok(existing) if existing.file_type().is_symlink() || !existing.is_dir() => {
                return Err(format!("destination directory conflicts with an existing non-directory: '{}'", destination.display()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(&destination)
                    .map_err(|e| format!("cannot create destination directory '{}': {e}", destination.display()))?;
            }
            Err(error) => return Err(format!("cannot inspect destination '{}': {error}", destination.display())),
        }
        for child in children {
            let child_relative = relative.join(child);
            if child_relative == Path::new(INIT_MARKER_PATH) {
                continue;
            }
            copy_asset_entry(data_root, &child_relative)?;
        }
        return Ok(());
    }

    // APK 资源不可能包含空目录或符号链接，列表为空即视为普通文件。
    let data = android_assets::read(relative)
        .map_err(|e| format!("cannot read packaged resource '{}': {e}", relative.display()))?;
    write_new_file(&destination, data_root, relative, &data)
}

#[cfg(target_os = "android")]
fn write_new_file(
    destination: &Path,
    data_root: &Path,
    relative: &Path,
    data: &[u8],
) -> Result<(), String> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create destination directory '{}': {e}", parent.display()))?;
    }
    reject_symlink_components(data_root, relative)?;

    match fs::symlink_metadata(destination) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(format!("destination exists but is not a regular file: '{}'", destination.display()));
            }
            return Ok(());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect destination '{}': {error}", destination.display())),
    }

    let mut output = match fs::OpenOptions::new().write(true).create_new(true).open(destination) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(()),
        Err(error) => return Err(format!("cannot create destination '{}': {error}", destination.display())),
    };
    let write_result = output
        .write_all(data)
        .and_then(|_| output.sync_all())
        .map_err(|e| format!("cannot write destination '{}': {e}", destination.display()));
    if write_result.is_err() {
        drop(output);
        let _ = fs::remove_file(destination);
    }
    write_result
}

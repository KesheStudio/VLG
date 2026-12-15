use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::Value;
use tauri::{AppHandle, Manager, Runtime};

use super::decrypt;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);
const INIT_LIST_PATH: &str = "config/init.res.list.json";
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

fn resolve_data_path<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
) -> Result<(PathBuf, PathBuf), String> {
    let relative = validate_relative_path(relative_path)?;
    let root = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("cannot resolve application data directory: {e}"))?;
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

/// Read a resource from app_data_dir. Decryption, when requested, happens only in memory.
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

/// Read a plaintext JSON resource from app_data_dir.
pub fn read_json_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
) -> Result<Value, String> {
    let bytes = read_resource(app, relative_path, false)?;
    serde_json::from_slice(&bytes)
        .map_err(|e| format!("JSON resource '{}' is invalid: {e}", relative_path))
}

/// Write plaintext bytes into app_data_dir. Existing files are replaced atomically.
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

/// Serialize a JSON value and write it as plaintext UTF-8.
pub fn write_json_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
    data: &Value,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(data)
        .map_err(|e| format!("cannot serialize JSON resource '{}': {e}", relative_path))?;
    write_resource(app, relative_path, &bytes)
}

fn validate_init_entry(value: &str) -> Result<PathBuf, String> {
    validate_relative_path(value).map_err(|_| {
        format!("invalid path '{value}' in {INIT_LIST_PATH}; only relative paths without '.' or '..' are allowed")
    })
}

fn ensure_source_inside(root: &Path, path: &Path) -> Result<(), String> {
    let canonical = fs::canonicalize(path)
        .map_err(|e| format!("cannot resolve packaged resource '{}': {e}", path.display()))?;
    if !canonical.starts_with(root) {
        return Err(format!("packaged resource escapes resource directory: '{}'", path.display()));
    }
    Ok(())
}

fn copy_one_file(
    source: &Path,
    destination: &Path,
    data_root: &Path,
    relative: &Path,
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
            return Ok(()); // Never overwrite user data or previously copied files.
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect destination '{}': {error}", destination.display())),
    }

    let mut input = fs::File::open(source)
        .map_err(|e| format!("cannot open packaged file '{}': {e}", source.display()))?;
    let mut output = match fs::OpenOptions::new().write(true).create_new(true).open(destination) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(()),
        Err(error) => return Err(format!("cannot create destination '{}': {error}", destination.display())),
    };
    let copy_result = (|| -> Result<(), String> {
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let count = input.read(&mut buffer)
                .map_err(|e| format!("cannot read packaged file '{}': {e}", source.display()))?;
            if count == 0 { break; }
            output.write_all(&buffer[..count])
                .map_err(|e| format!("cannot write destination '{}': {e}", destination.display()))?;
        }
        output.sync_all()
            .map_err(|e| format!("cannot flush destination '{}': {e}", destination.display()))?;
        Ok(())
    })();
    if copy_result.is_err() {
        drop(output);
        let _ = fs::remove_file(destination);
    }
    copy_result
}

fn copy_listed_entry(
    resource_root: &Path,
    data_root: &Path,
    relative: &Path,
) -> Result<(), String> {
    let source = resource_root.join(relative);
    let destination = data_root.join(relative);
    reject_symlink_components(data_root, relative)?;
    let metadata = fs::symlink_metadata(&source)
        .map_err(|e| format!("listed packaged resource '{}' does not exist or cannot be inspected: {e}", source.display()))?;
    if metadata.file_type().is_symlink() {
        return Err(format!("symbolic links are not supported in packaged resources: '{}'", source.display()));
    }
    ensure_source_inside(resource_root, &source)?;

    if metadata.is_file() {
        // user.json is the completion marker and must never be copied from the package.
        if relative == Path::new(INIT_MARKER_PATH) {
            return Ok(());
        }
        return copy_one_file(&source, &destination, data_root, relative);
    }
    if !metadata.is_dir() {
        return Err(format!("listed resource is neither a regular file nor directory: '{}'", source.display()));
    }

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

    let mut entries = fs::read_dir(&source)
        .map_err(|e| format!("cannot list packaged directory '{}': {e}", source.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("cannot read packaged directory '{}': {e}", source.display()))?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        let child_relative = relative.join(&name);
        let child_source = entry.path();
        let child_type = fs::symlink_metadata(&child_source)
            .map_err(|e| format!("cannot inspect packaged resource '{}': {e}", child_source.display()))?;
        if child_type.file_type().is_symlink() {
            return Err(format!("symbolic links are not supported in packaged resources: '{}'", child_source.display()));
        }
        if child_type.is_dir() {
            copy_listed_entry(resource_root, data_root, &child_relative)?;
        } else if child_type.is_file() {
            if child_relative != Path::new(INIT_MARKER_PATH) {
                copy_one_file(
                    &child_source,
                    &data_root.join(&child_relative),
                    data_root,
                    &child_relative,
                )?;
            }
        } else {
            return Err(format!("unsupported packaged resource type: '{}'", child_source.display()));
        }
    }
    Ok(())
}

/// Copy only paths listed in config/init.res.list.json. File bytes are copied unchanged.
/// config/user.json is created last and acts as the successful-initialization marker.
pub fn initialize_resources<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let data_root = app.path().app_data_dir()
        .map_err(|e| format!("cannot resolve application data directory: {e}"))?;
    let marker = data_root.join(INIT_MARKER_PATH);

    match fs::symlink_metadata(&marker) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => return Ok(()),
        Ok(_) => return Err(format!("initialization marker exists but is not a regular file: '{}'", marker.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect initialization marker '{}': {error}", marker.display())),
    }

    let resource_root = app.path().resource_dir()
        .map_err(|e| format!("cannot resolve packaged resource directory: {e}"))?;
    let canonical_resource_root = fs::canonicalize(&resource_root)
        .map_err(|e| format!("cannot resolve packaged resource directory '{}': {e}", resource_root.display()))?;
    let list_file = resource_root.join(INIT_LIST_PATH);
    let list_metadata = fs::symlink_metadata(&list_file)
        .map_err(|e| format!("cannot inspect resource initialization list '{}': {e}", list_file.display()))?;
    if list_metadata.file_type().is_symlink() || !list_metadata.is_file() {
        return Err(format!("resource initialization list must be a regular file: '{}'", list_file.display()));
    }
    ensure_source_inside(&canonical_resource_root, &list_file)?;
    let list_bytes = fs::read(&list_file)
        .map_err(|e| format!("cannot read resource initialization list '{}': {e}", list_file.display()))?;
    let entries: Vec<String> = serde_json::from_slice(&list_bytes)
        .map_err(|e| format!("resource initialization list '{}' is invalid JSON: {e}", list_file.display()))?;

    fs::create_dir_all(&data_root)
        .map_err(|e| format!("cannot create application data directory '{}': {e}", data_root.display()))?;

    for entry in entries {
        let relative = validate_init_entry(&entry)?;
        if relative == Path::new(INIT_MARKER_PATH) {
            continue;
        }
        copy_listed_entry(&canonical_resource_root, &data_root, &relative)?;
    }

    // The marker is deliberately the final write. Any previous error leaves it absent.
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

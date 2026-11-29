mod ast;
mod eval;
mod lexer;
mod parser;
mod syntax;

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path};
use tauri::{AppHandle, Manager, Runtime};

#[allow(non_snake_case)]
use crate::utils::crypto::FileAPI;

#[derive(Debug, Clone)]
pub struct RjsDocument {
    main: Value,
}
impl RjsDocument {
    pub fn main_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.main)
            .map_err(|e| format!("failed to serialize RJS main as JSON: {e}"))
    }
}

pub fn parse_resource<R: Runtime>(
    app: &AppHandle<R>,
    resource_path: &str,
    decrypt_json: bool,
) -> Result<RjsDocument, String> {
    let entry = entry_resource_path(app, resource_path)?;
    ensure_extension(&entry, "rjs")?;
    let mut loader = Loader {
        app,
        decrypt_json,
        active: HashSet::new(),
    };
    let exports = loader.load_rjs(&entry)?;
    let main = exports
        .get("main")
        .cloned()
        .ok_or_else(|| format!("RJS entry '{entry}' must export `main`"))?;
    if !main.is_object() {
        return Err(format!(
            "RJS entry '{entry}' export `main` must be an object"
        ));
    }
    Ok(RjsDocument { main })
}
pub fn parse_resource_json<R: Runtime>(
    app: &AppHandle<R>,
    resource_path: &str,
    decrypt_json: bool,
) -> Result<String, String> {
    parse_resource(app, resource_path, decrypt_json)?.main_json()
}

struct Loader<'a, R: Runtime> {
    app: &'a AppHandle<R>,
    decrypt_json: bool,
    active: HashSet<String>,
}
impl<'a, R: Runtime> Loader<'a, R> {
    fn read(&self, path: &str, should_decrypt: bool) -> Result<Vec<u8>, String> {
        FileAPI::read_resource(self.app, path, should_decrypt)
    }
    fn load_rjs(&mut self, path: &str) -> Result<HashMap<String, Value>, String> {
        if !self.active.insert(path.to_string()) {
            return Err(format!("cyclic RJS import detected at '{path}'"));
        }
        let result = (|| {
            let bytes = self.read(path, true)?;
            let source = std::str::from_utf8(&bytes)
                .map_err(|e| format!("RJS file '{path}' is not valid UTF-8: {e}"))?;
            let mut parser = parser::Parser::new(source).map_err(|e| format!("{path}: {e}"))?;
            let current = path.to_string();
            let mut import_loader = |specifier: &str| -> Result<HashMap<String, Value>, String> {
                let resolved = resolve_import(&current, specifier)?;
                if resolved.ends_with(".json") {
                    self.load_json(&resolved)
                } else {
                    self.load_rjs(&resolved)
                }
            };
            parser
                .parse(&mut import_loader)
                .map_err(|e| format!("{path}: {e}"))
        })();
        self.active.remove(path);
        result
    }
    fn load_json(&self, path: &str) -> Result<HashMap<String, Value>, String> {
        let bytes = self.read(path, self.decrypt_json)?;
        let source = std::str::from_utf8(&bytes)
            .map_err(|e| format!("JSON resource '{path}' is not valid UTF-8: {e}"))?;
        let json: Value = serde_json::from_str(source)
            .map_err(|e| format!("JSON resource '{path}' is invalid: {e}"))?;
        Ok(HashMap::from([("json".to_string(), json)]))
    }
}

fn entry_resource_path<R: Runtime>(
    app: &AppHandle<R>,
    supplied_path: &str,
) -> Result<String, String> {
    let root = app
        .path()
        .resource_dir()
        .map_err(|e| format!("cannot resolve Tauri resource directory: {e}"))?;

    let supplied = Path::new(supplied_path);

    // Native absolute paths (for example C:\\app\\resources\\level\\main.rjs)
    // are accepted only when they are inside Tauri's resource directory.
    if supplied.is_absolute() {
        if let Ok(relative) = supplied.strip_prefix(&root) {
            return normalize_resource_path(relative);
        }

        // A leading slash without a Windows drive/UNC prefix is also the
        // frontend's resource-root notation: /level/main.rjs.
        let has_windows_prefix =
            supplied_path.starts_with("\\\\") || supplied_path.as_bytes().get(1) == Some(&b':');
        if has_windows_prefix {
            return Err(format!(
                "RJS entry path is outside the resource directory: '{}'",
                supplied.display()
            ));
        }
    }

    // Frontend resource paths may be either /level/main.rjs or
    // level/main.rjs. Both are relative to resource_dir(), not the process
    // working directory. Normalize Windows separators as well.
    let resource_relative = supplied_path
        .trim_start_matches(|c| c == '/' || c == '\\')
        .replace('\\', "/");
    normalize_resource_path(Path::new(&resource_relative))
}
fn ensure_extension(path: &str, extension: &str) -> Result<(), String> {
    if Path::new(path).extension().and_then(|x| x.to_str()) == Some(extension) {
        Ok(())
    } else {
        Err(format!("resource '{path}' must use .{extension} extension"))
    }
}
fn resolve_import(current_file: &str, specifier: &str) -> Result<String, String> {
    let spec = Path::new(specifier);
    if spec.is_absolute() {
        return Err(format!("absolute imports are forbidden: '{specifier}'"));
    }
    let parent = Path::new(current_file)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    let joined = parent.join(spec);
    let normalized = normalize_resource_path(&joined)?;
    match Path::new(&normalized).extension().and_then(|x| x.to_str()) {
        Some("rjs") | Some("json") => Ok(normalized),
        _ => Err(format!(
            "unsupported import extension in '{specifier}'; expected .rjs or .json"
        )),
    }
}
fn normalize_resource_path(path: &Path) -> Result<String, String> {
    let mut parts: Vec<String> = Vec::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(p) => parts.push(p.to_string_lossy().to_string()),
            Component::ParentDir => {
                if parts.pop().is_none() {
                    return Err(format!(
                        "resource path escapes resource root: '{}'",
                        path.display()
                    ));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "absolute resource path is forbidden: '{}'",
                    path.display()
                ));
            }
        }
    }
    if parts.is_empty() {
        return Err("empty resource path".into());
    }
    Ok(parts.join("/"))
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn normalizes_resource_root_paths() {
        assert_eq!(
            normalize_resource_path(Path::new("level/character-list.rjs")).unwrap(),
            "level/character-list.rjs"
        );
        assert_eq!(
            normalize_resource_path(Path::new("./level/character-list.rjs")).unwrap(),
            "level/character-list.rjs"
        );
    }

    #[test]
    fn rejects_paths_escaping_resource_root() {
        assert!(normalize_resource_path(Path::new("../level/main.rjs")).is_err());
        assert!(normalize_resource_path(Path::new("level/../../main.rjs")).is_err());
    }
}

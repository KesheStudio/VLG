//! APK 资源访问。
//!
//! 安卓上 `resource_dir()` 返回的是 `asset://localhost/` 而不是磁盘路径，
//! `std::fs` 无法读取，必须经由 `AssetManager` 从 APK 中取流。

use std::path::{Component, Path};

use jni::objects::{JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};

const READ_BUFFER_SIZE: i32 = 64 * 1024;

enum AssetError {
    Jni(jni::errors::Error),
    Message(String),
}

impl From<jni::errors::Error> for AssetError {
    fn from(error: jni::errors::Error) -> Self {
        AssetError::Jni(error)
    }
}

impl std::fmt::Display for AssetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssetError::Jni(error) => write!(formatter, "{error}"),
            AssetError::Message(message) => formatter.write_str(message),
        }
    }
}

fn asset_name(relative: &Path) -> Result<String, String> {
    let mut name = String::new();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err(format!(
                "packaged asset path must only contain normal components: '{}'",
                relative.display()
            ));
        };
        if !name.is_empty() {
            name.push('/');
        }
        name.push_str(&part.to_string_lossy());
    }
    if name.is_empty() {
        return Err("packaged asset path is empty".into());
    }
    Ok(name)
}

fn clear_exception(env: &mut JNIEnv<'_>) {
    if let Ok(true) = env.exception_check() {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
}

fn with_assets<T>(
    action: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> Result<T, AssetError>,
) -> Result<T, String> {
    let context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }
        .map_err(|error| format!("cannot access the Android Java VM: {error}"))?;
    let mut guard = vm
        .attach_current_thread()
        .map_err(|error| format!("cannot attach to the Android Java VM: {error}"))?;
    let env: &mut JNIEnv<'_> = &mut guard;
    env.with_local_frame(64, move |env| {
        let context_object = unsafe { JObject::from_raw(context.context() as jni::sys::jobject) };
        let assets = env
            .call_method(
                &context_object,
                "getAssets",
                "()Landroid/content/res/AssetManager;",
                &[],
            )?
            .l()?;
        action(env, &assets)
    })
    .map_err(|error| format!("cannot access the packaged Android assets: {error}"))
}

fn list_names(
    env: &mut JNIEnv<'_>,
    assets: &JObject<'_>,
    name: &str,
) -> Result<Vec<String>, AssetError> {
    let path = env.new_string(name)?;
    let listing = match env.call_method(
        assets,
        "list",
        "(Ljava/lang/String;)[Ljava/lang/String;",
        &[JValue::Object(path.as_ref())],
    ) {
        Ok(value) => value.l()?,
        Err(error) => {
            clear_exception(env);
            return Err(AssetError::Message(format!(
                "cannot list packaged asset directory '{name}': {error}"
            )));
        }
    };
    if listing.is_null() {
        return Err(AssetError::Message(format!(
            "cannot list packaged asset directory '{name}': the asset manager returned no listing"
        )));
    }

    let listing = JObjectArray::from(listing);
    let length = env.get_array_length(&listing)?;
    let mut names = Vec::with_capacity(length as usize);
    for index in 0..length {
        let element = env.get_object_array_element(&listing, index)?;
        if element.is_null() {
            continue;
        }
        let element = JString::from(element);
        let value = env.get_string(&element)?;
        names.push(String::from(value));
    }
    names.sort();
    Ok(names)
}

fn read_content(
    env: &mut JNIEnv<'_>,
    assets: &JObject<'_>,
    name: &str,
) -> Result<Vec<u8>, AssetError> {
    let path = env.new_string(name)?;
    let stream = match env.call_method(
        assets,
        "open",
        "(Ljava/lang/String;)Ljava/io/InputStream;",
        &[JValue::Object(path.as_ref())],
    ) {
        Ok(value) => value.l()?,
        Err(error) => {
            clear_exception(env);
            return Err(AssetError::Message(format!(
                "cannot open packaged asset '{name}': {error}"
            )));
        }
    };

    let buffer = env.new_byte_array(READ_BUFFER_SIZE)?;
    let mut content = Vec::new();
    loop {
        let count = match env.call_method(
            &stream,
            "read",
            "([B)I",
            &[JValue::Object(buffer.as_ref())],
        ) {
            Ok(value) => value.i()?,
            Err(error) => {
                clear_exception(env);
                return Err(AssetError::Message(format!(
                    "cannot read packaged asset '{name}': {error}"
                )));
            }
        };
        if count <= 0 {
            break;
        }
        let mut region = vec![0i8; count as usize];
        env.get_byte_array_region(&buffer, 0, &mut region)?;
        content.extend(region.iter().map(|value| *value as u8));
    }

    let _ = env.call_method(&stream, "close", "()V", &[]);
    clear_exception(env);
    Ok(content)
}

/// 列出 APK 资源中某个目录下的直接子项（文件与目录都返回名字，已排序）。
/// 对单个文件调用时返回空列表。
pub fn list(relative: &Path) -> Result<Vec<String>, String> {
    let name = asset_name(relative)?;
    with_assets(|env, assets| list_names(env, assets, &name))
}

/// 读取 APK 资源中单个文件的全部字节。
pub fn read(relative: &Path) -> Result<Vec<u8>, String> {
    let name = asset_name(relative)?;
    with_assets(|env, assets| read_content(env, assets, &name))
}

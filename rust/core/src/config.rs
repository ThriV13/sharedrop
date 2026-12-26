//! Configuration load/save with the ShareDrop path and the legacy FilenDrop
//! fallback, ported from the Python `app.py` config handling.
//!
//! Load order: `SHAREDROP_CONFIG` or legacy `FILEN_DROP_CONFIG` env override,
//! then `~/.config/sharedrop/config.json`, then the legacy
//! `~/.config/filen-drop/config.json`. Saves always go to the new path (or
//! the env override) via a temporary file + rename with mode 0600; the legacy
//! file is never written or deleted.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::paths::{home_dir, normalize_cli_command};
use crate::{
    DEFAULT_CATEGORY_FOLDERS, EXPIRIES, PROTON_DEFAULT_CATEGORY_FOLDERS, PROVIDER_FILEN,
    CATEGORY_IMAGE, CATEGORY_OTHER, CATEGORY_VIDEO,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub provider: String,
    pub cli: String,
    /// Legacy key: mirrors `video_folder` on save, read as the video
    /// fallback on load (the Python legacy `folder` behavior).
    pub folder: String,
    pub image_folder: String,
    pub video_folder: String,
    pub other_folder: String,
    pub proton_cli: String,
    pub proton_image_folder: String,
    pub proton_video_folder: String,
    pub proton_other_folder: String,
    pub expires: String,
    pub downloadable: bool,
}

fn default_folder(category: &str) -> String {
    DEFAULT_CATEGORY_FOLDERS
        .iter()
        .find(|(key, _)| *key == category)
        .map(|(_, value)| value.to_string())
        .unwrap_or_default()
}

fn proton_default_folder(category: &str) -> String {
    PROTON_DEFAULT_CATEGORY_FOLDERS
        .iter()
        .find(|(key, _)| *key == category)
        .map(|(_, value)| value.to_string())
        .unwrap_or_default()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            provider: PROVIDER_FILEN.to_string(),
            cli: String::new(),
            folder: default_folder(CATEGORY_VIDEO),
            image_folder: default_folder(CATEGORY_IMAGE),
            video_folder: default_folder(CATEGORY_VIDEO),
            other_folder: default_folder(CATEGORY_OTHER),
            proton_cli: String::new(),
            proton_image_folder: proton_default_folder(CATEGORY_IMAGE),
            proton_video_folder: proton_default_folder(CATEGORY_VIDEO),
            proton_other_folder: proton_default_folder(CATEGORY_OTHER),
            expires: "7d".to_string(),
            downloadable: false,
        }
    }
}

/// The active config path: `SHAREDROP_CONFIG`, then legacy `FILEN_DROP_CONFIG`,
/// then the new default location.
pub fn config_path() -> PathBuf {
    for variable in ["SHAREDROP_CONFIG", "FILEN_DROP_CONFIG"] {
        if let Ok(value) = std::env::var(variable) {
            if !value.is_empty() {
                return PathBuf::from(value);
            }
        }
    }
    home_dir().join(".config").join("sharedrop").join("config.json")
}

pub fn legacy_config_path() -> PathBuf {
    home_dir()
        .join(".config")
        .join("filen-drop")
        .join("config.json")
}

/// Python `path_setting`: use the stripped string value when present and
/// non-empty, otherwise the fallback.
fn path_setting(obj: &serde_json::Map<String, serde_json::Value>, key: &str, fallback: &str) -> String {
    match obj.get(key) {
        Some(value) => {
            let stripped = value.as_str().unwrap_or("").trim();
            if stripped.is_empty() {
                fallback.to_string()
            } else {
                stripped.to_string()
            }
        }
        None => fallback.to_string(),
    }
}

/// Build a Config from a parsed JSON object, mirroring the Python widget
/// fallbacks: invalid provider -> filen, legacy `folder` -> video fallback,
/// unknown expiry -> "7d".
pub fn config_from_value(value: &serde_json::Value) -> Config {
    let mut config = Config::default();
    let obj = match value.as_object() {
        Some(obj) => obj,
        None => return config,
    };
    let str_field = |key: &str| obj.get(key).and_then(|v| v.as_str()).unwrap_or("");

    let raw_provider = obj
        .get("provider")
        .and_then(|v| v.as_str())
        .unwrap_or(PROVIDER_FILEN);
    config.provider = crate::normalize_provider(raw_provider)
        .unwrap_or_else(|_| PROVIDER_FILEN.to_string());

    config.cli = str_field("cli").trim().to_string();
    let legacy_folder = str_field("folder").trim().to_string();
    config.folder = legacy_folder.clone();
    let video_fallback = if legacy_folder.is_empty() {
        default_folder(CATEGORY_VIDEO)
    } else {
        legacy_folder
    };
    config.video_folder = path_setting(obj, "video_folder", &video_fallback);
    config.image_folder = path_setting(obj, "image_folder", &default_folder(CATEGORY_IMAGE));
    config.other_folder = path_setting(obj, "other_folder", &default_folder(CATEGORY_OTHER));
    config.proton_cli = str_field("proton_cli").trim().to_string();
    config.proton_video_folder =
        path_setting(obj, "proton_video_folder", &proton_default_folder(CATEGORY_VIDEO));
    config.proton_image_folder =
        path_setting(obj, "proton_image_folder", &proton_default_folder(CATEGORY_IMAGE));
    config.proton_other_folder =
        path_setting(obj, "proton_other_folder", &proton_default_folder(CATEGORY_OTHER));

    let expires = str_field("expires");
    config.expires = if EXPIRIES.contains(&expires) {
        expires.to_string()
    } else {
        "7d".to_string()
    };
    config.downloadable = obj
        .get("downloadable")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    config
}

/// Serialize to the exact key set the Python `_save_config` writes. The
/// legacy `folder` key mirrors `video_folder`; CLI paths are normalized.
pub fn config_to_value(config: &Config) -> serde_json::Value {
    serde_json::json!({
        "provider": config.provider,
        "cli": normalize_cli_command(&config.cli),
        "folder": config.video_folder,
        "image_folder": config.image_folder,
        "video_folder": config.video_folder,
        "other_folder": config.other_folder,
        "proton_cli": normalize_cli_command(&config.proton_cli),
        "proton_image_folder": config.proton_image_folder,
        "proton_video_folder": config.proton_video_folder,
        "proton_other_folder": config.proton_other_folder,
        "expires": config.expires,
        "downloadable": config.downloadable,
    })
}

pub fn load_config() -> Config {
    load_config_from(&config_path(), &legacy_config_path())
}

/// Try the new path first, then the legacy path. Read or JSON errors continue
/// to the next candidate; a non-object JSON value returns defaults immediately
/// (the Python behavior).
pub fn load_config_from(path: &Path, legacy_path: &Path) -> Config {
    let mut candidates = vec![path.to_path_buf()];
    if legacy_path != path {
        candidates.push(legacy_path.to_path_buf());
    }
    for candidate in candidates {
        match fs::read_to_string(&candidate) {
            Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(value) => {
                    return if value.is_object() {
                        config_from_value(&value)
                    } else {
                        Config::default()
                    };
                }
                Err(_) => continue,
            },
            Err(_) => continue,
        }
    }
    Config::default()
}

pub fn save_config(config: &Config) -> io::Result<()> {
    save_config_to(&config_path(), config)
}

/// Atomic write: temporary sibling file, mode 0600, then rename. Parent
/// directories are created as needed (the Python `_save_config`).
pub fn save_config_to(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(&config_to_value(config))?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(&temp, path)?;
    Ok(())
}

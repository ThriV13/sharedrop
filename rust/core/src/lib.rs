//! Provider-independent core logic for ShareDrop.
//!
//! Rust port of the Python `core.py` from the ShareDrop 0.4.0 draft, keeping
//! the same validation rules, argument-array command construction, URL
//! extraction, and failed-upload short-circuiting. Like the Python module,
//! this crate is Qt-free so the provider behavior is testable headlessly.

pub mod autostart;
pub mod classify;
pub mod commands;
pub mod config;
pub mod job;
pub mod paths;
pub mod url;

pub use classify::detect_file_category;
pub use commands::{build_commands, proton_expiration, validate_job, Commands};
pub use config::{
    config_from_value, config_path, config_to_value, legacy_config_path, load_config,
    load_config_from, save_config, save_config_to, Config,
};
pub use job::{default_category_folders, default_cli_command, run_job, CliOutput, Runner};
pub use paths::{
    make_category_remote_path, make_remote_path, normalize_cli_command, remote_file_parts,
    resolve_source,
};
pub use url::{clean_output, extract_public_url};

use std::path::PathBuf;

pub const PROVIDER_FILEN: &str = "filen";
pub const PROVIDER_PROTON: &str = "proton";

pub const PROTON_REMOTE_ROOTS: [&str; 3] = ["/my-files", "/devices", "/shared-with-me"];

pub const EXPIRIES: [&str; 8] = ["never", "1h", "6h", "1d", "3d", "7d", "14d", "30d"];

pub const CATEGORY_IMAGE: &str = "image";
pub const CATEGORY_VIDEO: &str = "video";
pub const CATEGORY_OTHER: &str = "other";

pub const DEFAULT_CATEGORY_FOLDERS: [(&str, &str); 3] = [
    (CATEGORY_IMAGE, "/Sharing/Photos"),
    (CATEGORY_VIDEO, "/Sharing/Clips"),
    (CATEGORY_OTHER, "/Sharing/Files"),
];

pub const PROTON_DEFAULT_CATEGORY_FOLDERS: [(&str, &str); 3] = [
    (CATEGORY_IMAGE, "/my-files/Sharing/Photos"),
    (CATEGORY_VIDEO, "/my-files/Sharing/Clips"),
    (CATEGORY_OTHER, "/my-files/Sharing/Files"),
];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Invalid job, path, or setting (the Python `ValueError` cases).
    #[error("{0}")]
    Validation(String),
    /// A failed upload, staging, or public-link operation (Python `ShareError`).
    #[error("{0}")]
    Share(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn validation(message: impl Into<String>) -> Error {
    Error::Validation(message.into())
}

pub(crate) fn share(message: impl Into<String>) -> Error {
    Error::Share(message.into())
}

pub fn provider_label(provider: &str) -> &'static str {
    if provider == PROVIDER_PROTON {
        "Proton Drive"
    } else {
        "Filen.io"
    }
}

pub fn category_label(category: &str) -> Option<&'static str> {
    match category {
        CATEGORY_IMAGE => Some("Image"),
        CATEGORY_VIDEO => Some("Video"),
        CATEGORY_OTHER => Some("Other"),
        _ => None,
    }
}

pub fn normalize_provider(value: &str) -> Result<String> {
    let normalized = if value.is_empty() {
        PROVIDER_FILEN
    } else {
        value
    }
    .trim()
    .to_lowercase();
    if normalized != PROVIDER_FILEN && normalized != PROVIDER_PROTON {
        return Err(validation("Unsupported storage provider."));
    }
    Ok(normalized)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareJob {
    pub source: PathBuf,
    pub remote: String,
    pub expires: String,
    pub downloadable: bool,
    pub category: String,
    pub provider: String,
}

impl ShareJob {
    /// Defaults match the Python dataclass: expires "7d", downloadable false,
    /// category "other", provider "filen".
    pub fn new(source: PathBuf, remote: impl Into<String>) -> Self {
        Self {
            source,
            remote: remote.into(),
            expires: "7d".to_string(),
            downloadable: false,
            category: CATEGORY_OTHER.to_string(),
            provider: PROVIDER_FILEN.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareResult {
    pub url: String,
    pub log: String,
}

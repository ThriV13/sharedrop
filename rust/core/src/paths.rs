//! Remote-path construction and validation, ported from the Python `paths`
//! helpers in `core.py`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::{category_label, validation, Result};

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

/// Expand a leading `~` or `~/` without invoking a shell (the Python
/// `os.path.expanduser` subset used by the app; `~user` is not supported).
pub fn expand_tilde(value: &str) -> String {
    if value == "~" {
        return home_dir().to_string_lossy().into_owned();
    }
    if let Some(rest) = value.strip_prefix("~/") {
        return format!("{}/{}", home_dir().to_string_lossy(), rest);
    }
    value.to_string()
}

/// Trim the command and expand a leading tilde without invoking a shell.
pub fn normalize_cli_command(value: &str) -> String {
    expand_tilde(value.trim())
}

/// Resolve a source path the way the Python `Path.expanduser().resolve()`
/// does for existing files; missing files fall back to a lexical absolute
/// path so callers can produce their context-specific error messages.
pub fn resolve_source(source: &Path) -> PathBuf {
    let expanded = expand_tilde(&source.to_string_lossy());
    let path = PathBuf::from(expanded);
    std::fs::canonicalize(&path).unwrap_or_else(|_| std::path::absolute(&path).unwrap_or(path))
}

pub fn make_remote_path(folder: &str, filename: &str) -> Result<String> {
    let folder = folder.trim();
    if !folder.starts_with('/') {
        return Err(validation("The destination folder must be an absolute path."));
    }
    if folder.chars().any(|c| (c as u32) < 32) {
        return Err(validation(
            "The destination folder contains unsupported control characters.",
        ));
    }
    if folder.split('/').any(|segment| segment == "..") {
        return Err(validation("The destination folder cannot contain '..'."));
    }
    if filename.is_empty()
        || filename == "."
        || filename == ".."
        || filename != filename.trim()
    {
        return Err(validation(
            "The file name is empty or has unsupported surrounding whitespace.",
        ));
    }
    if filename.contains('/') || filename.chars().any(|c| (c as u32) < 32) {
        return Err(validation("The file name contains unsupported characters."));
    }

    let parts: Vec<&str> = folder
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    let normalized_folder = format!("/{}", parts.join("/"));
    if normalized_folder == "/" {
        Ok(format!("/{filename}"))
    } else {
        Ok(format!("{normalized_folder}/{filename}"))
    }
}

pub fn make_category_remote_path(
    category: &str,
    folders: &HashMap<String, String>,
    filename: &str,
) -> Result<String> {
    let label = category_label(category).ok_or_else(|| validation("Unsupported file category."))?;
    let folder = folders.get(category).cloned().unwrap_or_default();
    if folder.trim().is_empty() {
        return Err(validation(format!(
            "Enter a destination folder for {} files.",
            label.to_lowercase()
        )));
    }
    make_remote_path(&folder, filename)
}

/// Return the parent folder and basename required by Proton Drive.
pub fn remote_file_parts(remote: &str) -> Result<(String, String)> {
    match remote.rfind('/') {
        Some(index) if index > 0 && index < remote.len() - 1 => Ok((
            remote[..index].to_string(),
            remote[index + 1..].to_string(),
        )),
        _ => Err(validation(
            "The remote file path must include a parent folder and file name.",
        )),
    }
}

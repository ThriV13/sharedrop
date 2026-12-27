//! Freedesktop autostart entry management: lets the app start with the
//! desktop session in the background (tray only) via a
//! `~/.config/autostart/sharedrop.desktop` entry.
//!
//! The directory can be overridden with `SHAREDROP_AUTOSTART_DIR` (used by
//! the headless self-tests so the maintainer's real autostart directory is
//! never touched). All functions take the directory explicitly so the logic
//! is unit-testable with temporary directories.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::paths::home_dir;

/// The autostart directory: `SHAREDROP_AUTOSTART_DIR` env override, then
/// `~/.config/autostart`.
pub fn default_autostart_dir() -> PathBuf {
    if let Ok(value) = std::env::var("SHAREDROP_AUTOSTART_DIR") {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    home_dir().join(".config").join("autostart")
}

/// Path of the autostart desktop entry inside `dir`.
pub fn entry_path(dir: &Path) -> PathBuf {
    dir.join("sharedrop.desktop")
}

/// The desktop entry contents. The executable path is quoted per the
/// desktop entry spec so paths containing spaces still work; the app is
/// started with `--background` (window hidden, tray icon only).
pub fn entry_contents(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=ShareDrop\n\
         Comment=Upload a file and create a public link\n\
         Exec=\"{}\" --background\n\
         Icon=sharedrop\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        exe.display()
    )
}

/// Whether the autostart entry exists in `dir`.
pub fn is_enabled(dir: &Path) -> bool {
    entry_path(dir).is_file()
}

/// Write the autostart entry (atomic temp file + rename, mode 0644).
pub fn enable(dir: &Path, exe: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = entry_path(dir);
    let temp = dir.join(".sharedrop.desktop.tmp");
    fs::write(&temp, entry_contents(exe))?;
    fs::rename(&temp, &path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
    }
    Ok(())
}

/// Remove the autostart entry if present; missing entry is not an error.
pub fn disable(dir: &Path) -> io::Result<()> {
    let path = entry_path(dir);
    if path.exists() {
        fs::remove_file(&path)?;
    }
    Ok(())
}

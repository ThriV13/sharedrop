//! Tests for the autostart module: entry contents, enable/disable round
//! trip, and the env-overridden default directory.

use std::path::PathBuf;

use sharedrop_core::autostart::{
    default_autostart_dir, disable, enable, entry_contents, entry_path, is_enabled,
};

#[test]
fn entry_contents_has_background_exec() {
    let contents = entry_contents(&PathBuf::from("/usr/bin/sharedrop"));
    assert!(contents.contains("[Desktop Entry]"));
    assert!(contents.contains("Type=Application"));
    assert!(contents.contains("Name=ShareDrop"));
    assert!(contents.contains("Exec=\"/usr/bin/sharedrop\" --background"));
    assert!(contents.contains("Icon=sharedrop"));
    assert!(contents.contains("Terminal=false"));
}

#[test]
fn entry_contents_quotes_paths_with_spaces() {
    let contents = entry_contents(&PathBuf::from("/opt/My Apps/sharedrop"));
    assert!(contents.contains("Exec=\"/opt/My Apps/sharedrop\" --background"));
}

#[test]
fn enable_then_disable_round_trip() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("autostart");
    assert!(!is_enabled(&dir));

    enable(&dir, &PathBuf::from("/usr/bin/sharedrop")).unwrap();
    assert!(is_enabled(&dir));
    let written = std::fs::read_to_string(entry_path(&dir)).unwrap();
    assert_eq!(written, entry_contents(&PathBuf::from("/usr/bin/sharedrop")));

    disable(&dir).unwrap();
    assert!(!is_enabled(&dir));
    // Disabling again (entry already gone) is not an error.
    disable(&dir).unwrap();
}

#[test]
fn enable_creates_missing_directory() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("deep").join("autostart");
    assert!(!dir.exists());
    enable(&dir, &PathBuf::from("/usr/bin/sharedrop")).unwrap();
    assert!(entry_path(&dir).is_file());
}

#[test]
fn default_dir_honors_env_override() {
    let temp = tempfile::tempdir().unwrap();
    let original = std::env::var("SHAREDROP_AUTOSTART_DIR").ok();
    std::env::set_var("SHAREDROP_AUTOSTART_DIR", temp.path());
    assert_eq!(default_autostart_dir(), temp.path());
    match original {
        Some(value) => std::env::set_var("SHAREDROP_AUTOSTART_DIR", value),
        None => std::env::remove_var("SHAREDROP_AUTOSTART_DIR"),
    }
}

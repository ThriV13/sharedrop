//! Tests for the Rust config module (milestone 2): path resolution, legacy
//! fallback, Python-compatible field fallbacks, and atomic saves.

use std::path::PathBuf;
use std::sync::Mutex;

use sharedrop_core::*;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn restore_env(key: &str, original: Option<String>) {
    match original {
        Some(value) => std::env::set_var(key, value),
        None => std::env::remove_var(key),
    }
}

#[test]
fn defaults_when_no_files_exist() {
    let temp = tempfile::tempdir().unwrap();
    let config = load_config_from(
        &temp.path().join("new.json"),
        &temp.path().join("legacy.json"),
    );
    assert_eq!(config, Config::default());
    assert_eq!(config.provider, PROVIDER_FILEN);
    assert_eq!(config.expires, "7d");
    assert_eq!(config.video_folder, "/Sharing/Clips");
    assert_eq!(config.proton_video_folder, "/my-files/Sharing/Clips");
}

#[test]
fn legacy_fallback_loads_legacy_values() {
    let temp = tempfile::tempdir().unwrap();
    let new_path = temp.path().join("new.json");
    let legacy_path = temp.path().join("legacy.json");
    std::fs::write(
        &legacy_path,
        r#"{"provider": "proton", "folder": "/Custom/Clips", "expires": "3d"}"#,
    )
    .unwrap();
    let config = load_config_from(&new_path, &legacy_path);
    assert_eq!(config.provider, PROVIDER_PROTON);
    // Legacy `folder` becomes the video destination when video_folder is absent.
    assert_eq!(config.folder, "/Custom/Clips");
    assert_eq!(config.video_folder, "/Custom/Clips");
    assert_eq!(config.expires, "3d");
    // Untouched keys keep their defaults.
    assert_eq!(config.image_folder, "/Sharing/Photos");
    assert_eq!(config.proton_image_folder, "/my-files/Sharing/Photos");
}

#[test]
fn new_path_wins_over_legacy() {
    let temp = tempfile::tempdir().unwrap();
    let new_path = temp.path().join("new.json");
    let legacy_path = temp.path().join("legacy.json");
    std::fs::write(&new_path, r#"{"provider": "filen"}"#).unwrap();
    std::fs::write(&legacy_path, r#"{"provider": "proton"}"#).unwrap();
    let config = load_config_from(&new_path, &legacy_path);
    assert_eq!(config.provider, PROVIDER_FILEN);
}

#[test]
fn invalid_json_continues_to_legacy() {
    let temp = tempfile::tempdir().unwrap();
    let new_path = temp.path().join("new.json");
    let legacy_path = temp.path().join("legacy.json");
    std::fs::write(&new_path, "not json{").unwrap();
    std::fs::write(&legacy_path, r#"{"provider": "proton"}"#).unwrap();
    let config = load_config_from(&new_path, &legacy_path);
    assert_eq!(config.provider, PROVIDER_PROTON);
}

#[test]
fn non_object_json_returns_defaults_immediately() {
    let temp = tempfile::tempdir().unwrap();
    let new_path = temp.path().join("new.json");
    let legacy_path = temp.path().join("legacy.json");
    std::fs::write(&new_path, "[1, 2, 3]").unwrap();
    std::fs::write(&legacy_path, r#"{"provider": "proton"}"#).unwrap();
    let config = load_config_from(&new_path, &legacy_path);
    assert_eq!(config, Config::default());
}

#[test]
fn invalid_provider_and_expiry_fall_back() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("config.json");
    std::fs::write(
        &path,
        r#"{"provider": "namespace", "expires": "fortnight", "downloadable": true}"#,
    )
    .unwrap();
    let config = load_config_from(&path, &temp.path().join("missing.json"));
    assert_eq!(config.provider, PROVIDER_FILEN);
    assert_eq!(config.expires, "7d");
    assert!(config.downloadable);
}

#[test]
fn save_is_atomic_with_permissions_and_round_trips() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("nested").join("config.json");
    let mut config = Config::default();
    config.provider = PROVIDER_PROTON.to_string();
    config.cli = "/opt/filen".to_string();
    config.video_folder = "/Custom/Videos".to_string();
    config.expires = "14d".to_string();
    config.downloadable = true;

    save_config_to(&path, &config).unwrap();

    // Parent directories were created; no temporary file remains.
    assert!(path.is_file());
    assert!(!path.with_extension("tmp").exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    // The legacy `folder` key mirrors `video_folder` on save.
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written["folder"], "/Custom/Videos");
    assert_eq!(written["video_folder"], "/Custom/Videos");

    // Round trip: loading what was saved returns the same config.
    let loaded = load_config_from(&path, &temp.path().join("missing.json"));
    assert_eq!(loaded.provider, PROVIDER_PROTON);
    assert_eq!(loaded.video_folder, "/Custom/Videos");
    assert_eq!(loaded.folder, "/Custom/Videos");
    assert_eq!(loaded.expires, "14d");
    assert!(loaded.downloadable);
    assert_eq!(loaded.cli, "/opt/filen");
}

#[test]
fn env_overrides_select_the_config_path() {
    let _guard = ENV_LOCK.lock().unwrap();
    let original_new = std::env::var("SHAREDROP_CONFIG").ok();
    let original_legacy = std::env::var("FILEN_DROP_CONFIG").ok();

    std::env::set_var("SHAREDROP_CONFIG", "/tmp/sharedrop-env-test.json");
    std::env::remove_var("FILEN_DROP_CONFIG");
    assert_eq!(config_path(), PathBuf::from("/tmp/sharedrop-env-test.json"));

    // Legacy env var is still honored when the new one is unset.
    std::env::remove_var("SHAREDROP_CONFIG");
    std::env::set_var("FILEN_DROP_CONFIG", "/tmp/filendrop-legacy-env.json");
    assert_eq!(config_path(), PathBuf::from("/tmp/filendrop-legacy-env.json"));

    restore_env("SHAREDROP_CONFIG", original_new);
    restore_env("FILEN_DROP_CONFIG", original_legacy);
}

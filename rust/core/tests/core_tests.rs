//! Port of the Python `tests/test_core.py` (general and Filen compatibility
//! tests) against the Rust `sharedrop-core` crate.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use sharedrop_core::*;

/// Serializes tests that mutate process environment variables.
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn source() -> PathBuf {
    // The Python tests use Path(__file__).resolve(); use this test file.
    std::fs::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/core_tests.rs"))
        .expect("test file exists")
}

fn source_string() -> String {
    source().to_string_lossy().into_owned()
}

fn make_job() -> ShareJob {
    ShareJob::new(source(), "/Replays/clip one.mp4")
}

fn restore_env(key: &str, original: Option<String>) {
    match original {
        Some(value) => std::env::set_var(key, value),
        None => std::env::remove_var(key),
    }
}

fn folders() -> HashMap<String, String> {
    HashMap::from([
        (CATEGORY_IMAGE.to_string(), "/Sharing/Photos".to_string()),
        (CATEGORY_VIDEO.to_string(), "/Sharing/Clips".to_string()),
        (CATEGORY_OTHER.to_string(), "/Sharing/Files".to_string()),
    ])
}

#[test]
fn remote_path_normalizes_folder() {
    assert_eq!(
        make_remote_path("/Replays//clips/./", "clip.mp4").unwrap(),
        "/Replays/clips/clip.mp4"
    );
    assert_eq!(make_remote_path("/", "clip.mp4").unwrap(), "/clip.mp4");
}

#[test]
fn remote_path_rejects_parent_traversal() {
    assert!(matches!(
        make_remote_path("/Replays/../Private", "clip.mp4"),
        Err(Error::Validation(_))
    ));
}

#[test]
fn commands_use_argv_and_requested_public_settings() {
    let job = make_job();
    let commands = build_commands(&job, "/opt/Filen CLI/filen", None, None).unwrap();
    assert_eq!(
        commands.upload,
        vec![
            "/opt/Filen CLI/filen".to_string(),
            "--no-input".to_string(),
            "upload".to_string(),
            "--resume".to_string(),
            source_string(),
            "/Replays/clip one.mp4".to_string(),
        ]
    );
    assert_eq!(
        commands.link,
        vec![
            "/opt/Filen CLI/filen".to_string(),
            "--no-input".to_string(),
            "public-link".to_string(),
            "/Replays/clip one.mp4".to_string(),
            "--expires".to_string(),
            "7d".to_string(),
            "--no-password".to_string(),
            "--no-download".to_string(),
        ]
    );
}

#[test]
fn extract_url_from_noisy_ansi_output() {
    let output = "\x1b[32mPublic link saved.\x1b[0m\nhttps://app.filen.io/#/f/abc%23key\n";
    assert_eq!(
        extract_public_url(output, PROVIDER_FILEN).unwrap(),
        Some("https://app.filen.io/#/f/abc%23key".to_string())
    );
}

#[test]
fn run_job_uploads_then_creates_link() {
    let job = make_job();
    let commands: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let runner = |command: &[String]| -> std::io::Result<CliOutput> {
        commands.borrow_mut().push(command.to_vec());
        if command[2] == "upload" {
            Ok(CliOutput {
                code: 0,
                stdout: "Uploaded\n".to_string(),
                stderr: String::new(),
            })
        } else {
            Ok(CliOutput {
                code: 0,
                stdout: "Public link saved.\nhttps://app.filen.io/#/f/abc%23key\n".to_string(),
                stderr: String::new(),
            })
        }
    };
    let result = run_job(&job, "filen", Some(&runner), None).unwrap();
    let recorded = commands.borrow();
    let actions: Vec<&str> = recorded.iter().map(|c| c[2].as_str()).collect();
    assert_eq!(actions, vec!["upload", "public-link"]);
    assert_eq!(result.url, "https://app.filen.io/#/f/abc%23key");
}

#[test]
fn failed_upload_does_not_create_public_link() {
    let job = make_job();
    let commands: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let runner = |command: &[String]| -> std::io::Result<CliOutput> {
        commands.borrow_mut().push(command.to_vec());
        Ok(CliOutput {
            code: 1,
            stdout: String::new(),
            stderr: "upload failed".to_string(),
        })
    };
    let result = run_job(&job, "filen", Some(&runner), None);
    assert!(matches!(result, Err(Error::Share(_))));
    assert_eq!(commands.borrow().len(), 1);
}

#[test]
fn missing_url_is_an_error() {
    let job = make_job();
    let runner = |_command: &[String]| -> std::io::Result<CliOutput> {
        Ok(CliOutput {
            code: 0,
            stdout: "Done".to_string(),
            stderr: String::new(),
        })
    };
    assert!(matches!(
        run_job(&job, "filen", Some(&runner), None),
        Err(Error::Share(_))
    ));
}

#[test]
fn editable_public_filename_is_used_in_remote_path() {
    assert_eq!(
        make_remote_path("/Sharing/Clips", "Renamed clip.mp4").unwrap(),
        "/Sharing/Clips/Renamed clip.mp4"
    );
}

#[test]
fn public_filename_rejects_paths_and_surrounding_whitespace() {
    for filename in ["../clip.mp4", "folder/clip.mp4", " clip.mp4", "clip.mp4 "] {
        assert!(
            matches!(
                make_remote_path("/Sharing/Clips", filename),
                Err(Error::Validation(_))
            ),
            "filename {filename:?} should be rejected"
        );
    }
}

#[test]
fn cli_home_is_expanded_without_a_shell() {
    let _guard = ENV_LOCK.lock().unwrap();
    let original = std::env::var("HOME").ok();
    std::env::set_var("HOME", "/home/test");
    let job = make_job();
    let commands = build_commands(&job, "~/bin/filen", None, None).unwrap();
    assert_eq!(commands.upload[0], "/home/test/bin/filen");
    assert_eq!(commands.link[0], "/home/test/bin/filen");
    restore_env("HOME", original);
}

#[test]
fn default_cli_falls_back_to_standard_install() {
    let _guard = ENV_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let cli = home.join(".filen-cli").join("bin").join("filen");
    std::fs::create_dir_all(cli.parent().unwrap()).unwrap();
    std::fs::write(&cli, b"#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let empty_path = home.join("empty-bin");
    std::fs::create_dir_all(&empty_path).unwrap();

    let original_home = std::env::var("HOME").ok();
    let original_path = std::env::var("PATH").ok();
    std::env::set_var("HOME", home);
    std::env::set_var("PATH", &empty_path);
    let found = default_cli_command(PROVIDER_FILEN).unwrap();
    assert_eq!(found, cli.to_string_lossy());
    restore_env("HOME", original_home);
    restore_env("PATH", original_path);
}

#[test]
fn detects_image_video_and_other_files() {
    assert_eq!(
        detect_file_category(Path::new("photo.unknown"), Some("image/x-custom")),
        CATEGORY_IMAGE
    );
    assert_eq!(
        detect_file_category(Path::new("clip.mp4"), Some("video/mp4")),
        CATEGORY_VIDEO
    );
    assert_eq!(
        detect_file_category(Path::new("document.pdf"), Some("application/pdf")),
        CATEGORY_OTHER
    );
}

#[test]
fn extension_fallback_handles_generic_mime_and_case() {
    assert_eq!(
        detect_file_category(Path::new("PHOTO.PNG"), Some("application/octet-stream")),
        CATEGORY_IMAGE
    );
    assert_eq!(
        detect_file_category(Path::new("CLIP.MP4"), Some("application/octet-stream")),
        CATEGORY_VIDEO
    );
    assert_eq!(
        detect_file_category(Path::new("archive.bin"), Some("application/octet-stream")),
        CATEGORY_OTHER
    );
}

#[test]
fn category_remote_path_uses_the_selected_folder() {
    let folders = folders();
    assert_eq!(
        make_category_remote_path(CATEGORY_IMAGE, &folders, "photo.png").unwrap(),
        "/Sharing/Photos/photo.png"
    );
    assert_eq!(
        make_category_remote_path(CATEGORY_VIDEO, &folders, "clip.mp4").unwrap(),
        "/Sharing/Clips/clip.mp4"
    );
    assert_eq!(
        make_category_remote_path(CATEGORY_OTHER, &folders, "notes.txt").unwrap(),
        "/Sharing/Files/notes.txt"
    );
}

#[test]
fn category_remote_path_rejects_invalid_category_or_folder() {
    let empty: HashMap<String, String> = HashMap::new();
    assert!(matches!(
        make_category_remote_path("unknown", &empty, "file.txt"),
        Err(Error::Validation(_))
    ));
    assert!(matches!(
        make_category_remote_path(CATEGORY_OTHER, &empty, "file.txt"),
        Err(Error::Validation(_))
    ));
    let traversal = HashMap::from([(CATEGORY_IMAGE.to_string(), "/Sharing/../Private".to_string())]);
    assert!(matches!(
        make_category_remote_path(CATEGORY_IMAGE, &traversal, "photo.png"),
        Err(Error::Validation(_))
    ));
}

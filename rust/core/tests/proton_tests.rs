//! Port of the Python `tests/test_proton.py` (Proton command, expiration,
//! URL, staging, and failure tests) against the Rust `sharedrop-core` crate.

use std::cell::RefCell;
use std::path::PathBuf;

use chrono::{DateTime, TimeZone, Utc};
use sharedrop_core::*;

const PROTON_URL: &str = "https://drive.proton.me/urls/abc123#public-key";

fn fixed_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

fn source() -> PathBuf {
    std::fs::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/proton_tests.rs"))
        .expect("test file exists")
}

fn source_name() -> String {
    source()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

fn make_job(remote: &str, expires: &str) -> ShareJob {
    let mut job = ShareJob::new(source(), remote);
    job.expires = expires.to_string();
    job.category = CATEGORY_OTHER.to_string();
    job.provider = PROVIDER_PROTON.to_string();
    job
}

#[test]
fn proton_commands_use_parent_folder_and_json_link() {
    let remote = format!("/my-files/Sharing/Files/{}", source_name());
    let job = make_job(&remote, "7d");
    let commands =
        build_commands(&job, "/opt/Proton Drive/proton-drive", None, Some(fixed_now())).unwrap();
    assert_eq!(
        commands.upload,
        vec![
            "/opt/Proton Drive/proton-drive".to_string(),
            "filesystem".to_string(),
            "upload".to_string(),
            "--json".to_string(),
            "--skip-thumbnails".to_string(),
            "--folder-conflict-strategy".to_string(),
            "merge".to_string(),
            "--file-conflict-strategy".to_string(),
            "create-new-revision".to_string(),
            source().to_string_lossy().into_owned(),
            "/my-files/Sharing/Files".to_string(),
        ]
    );
    assert_eq!(
        commands.link,
        vec![
            "/opt/Proton Drive/proton-drive".to_string(),
            "sharing".to_string(),
            "set-url".to_string(),
            "--json".to_string(),
            "--role".to_string(),
            "viewer".to_string(),
            "--expiration".to_string(),
            "2026-01-08T00:00:00Z".to_string(),
            remote,
        ]
    );
}

#[test]
fn proton_expiration_is_iso_and_never_omits_option() {
    assert_eq!(
        proton_expiration("1h", Some(fixed_now())).unwrap(),
        Some("2026-01-01T01:00:00Z".to_string())
    );
    assert_eq!(proton_expiration("never", Some(fixed_now())).unwrap(), None);
    let remote = format!("/my-files/Sharing/Files/{}", source_name());
    let job = make_job(&remote, "never");
    let commands = build_commands(&job, "proton-drive", None, Some(fixed_now())).unwrap();
    assert!(!commands.link.iter().any(|arg| arg == "--expiration"));
}

#[test]
fn proton_url_is_read_from_json_with_surrounding_noise() {
    let output = format!(
        "CLI notice\n{}\n",
        serde_json::json!({"urlAccess": {"url": PROTON_URL}})
    );
    assert_eq!(
        extract_public_url(&output, PROVIDER_PROTON).unwrap(),
        Some(PROTON_URL.to_string())
    );
    let wrong_host =
        serde_json::json!({"urlAccess": {"url": "https://example.invalid/urls/abc"}}).to_string();
    assert_eq!(extract_public_url(&wrong_host, PROVIDER_PROTON).unwrap(), None);
    assert_eq!(extract_public_url("not json", PROVIDER_PROTON).unwrap(), None);
}

#[test]
fn proton_run_job_stages_an_edited_remote_name() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("original.txt");
    std::fs::write(&source, b"proton test content").unwrap();
    let remote = "/my-files/Sharing/Files/renamed.txt";
    let mut job = ShareJob::new(source.clone(), remote);
    job.category = CATEGORY_OTHER.to_string();
    job.provider = PROVIDER_PROTON.to_string();

    let commands: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let staged_paths: RefCell<Vec<PathBuf>> = RefCell::new(Vec::new());
    let runner = |command: &[String]| -> std::io::Result<CliOutput> {
        commands.borrow_mut().push(command.to_vec());
        if command.len() > 2 && command[1] == "filesystem" && command[2] == "upload" {
            let staged = PathBuf::from(&command[command.len() - 2]);
            assert_eq!(
                staged.file_name().unwrap().to_string_lossy(),
                "renamed.txt"
            );
            assert_eq!(std::fs::read(&staged).unwrap(), b"proton test content");
            staged_paths.borrow_mut().push(staged);
            Ok(CliOutput {
                code: 0,
                stdout: serde_json::json!({"transferredItems": 1, "failedItems": 0}).to_string(),
                stderr: String::new(),
            })
        } else if command.len() > 2 && command[1] == "sharing" && command[2] == "set-url" {
            Ok(CliOutput {
                code: 0,
                stdout: serde_json::json!({"urlAccess": {"url": PROTON_URL}}).to_string(),
                stderr: String::new(),
            })
        } else {
            panic!("unexpected command: {command:?}")
        }
    };

    let result = run_job(&job, "proton-drive", Some(&runner), Some(fixed_now())).unwrap();
    assert_eq!(result.url, PROTON_URL);

    let recorded = commands.borrow();
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].last().unwrap(), "/my-files/Sharing/Files");
    assert_eq!(recorded[1].last().unwrap(), &remote.to_string());
    // The local source is never renamed and the staged item is removed.
    assert_eq!(
        source.file_name().unwrap().to_string_lossy(),
        "original.txt"
    );
    assert_eq!(std::fs::read(&source).unwrap(), b"proton test content");
    let staged = staged_paths.borrow();
    assert_eq!(staged.len(), 1);
    assert!(!staged[0].exists());
}

#[test]
fn proton_failed_upload_does_not_create_a_link() {
    let remote = format!("/my-files/Sharing/Files/{}", source_name());
    let job = make_job(&remote, "7d");
    let commands: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let runner = |command: &[String]| -> std::io::Result<CliOutput> {
        commands.borrow_mut().push(command.to_vec());
        Ok(CliOutput {
            code: 1,
            stdout: String::new(),
            stderr: "upload failed".to_string(),
        })
    };
    let result = run_job(&job, "proton-drive", Some(&runner), None);
    match result {
        Err(Error::Share(message)) => assert!(message.contains("Proton Drive")),
        other => panic!("expected Share error, got {other:?}"),
    }
    assert_eq!(commands.borrow().len(), 1);
}

#[test]
fn proton_rejects_invalid_root_and_unprepared_name_mismatch() {
    let remote = format!("/Sharing/Files/{}", source_name());
    let job = make_job(&remote, "7d");
    assert!(matches!(
        validate_job(&job, "proton-drive"),
        Err(Error::Validation(_))
    ));

    let mismatched = make_job("/my-files/Sharing/Files/renamed.py", "7d");
    assert!(matches!(
        build_commands(&mismatched, "proton-drive", None, Some(fixed_now())),
        Err(Error::Validation(_))
    ));
}

#[test]
fn proton_default_folders_are_under_my_files() {
    let folders = default_category_folders(PROVIDER_PROTON).unwrap();
    assert_eq!(
        folders.get(CATEGORY_IMAGE).map(String::as_str),
        Some("/my-files/Sharing/Photos")
    );
    assert_eq!(
        folders.get(CATEGORY_VIDEO).map(String::as_str),
        Some("/my-files/Sharing/Clips")
    );
    assert_eq!(
        folders.get(CATEGORY_OTHER).map(String::as_str),
        Some("/my-files/Sharing/Files")
    );
}

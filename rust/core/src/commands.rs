//! Job validation, Proton expiration conversion, and provider-specific
//! argument-array command construction, ported from the Python `core.py`.

use std::path::Path;

use chrono::{DateTime, Duration, Utc};

use crate::paths::{normalize_cli_command, remote_file_parts, resolve_source};
use crate::{
    category_label, validation, Result, ShareJob, EXPIRIES, PROVIDER_FILEN, PROVIDER_PROTON,
    PROTON_REMOTE_ROOTS,
};

/// The two argument arrays: upload first, public link second. No shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commands {
    pub upload: Vec<String>,
    pub link: Vec<String>,
}

pub fn validate_job(job: &ShareJob, cli: &str) -> Result<()> {
    let provider = crate::normalize_provider(&job.provider)?;
    let label = crate::provider_label(&provider);
    if normalize_cli_command(cli).is_empty() {
        return Err(validation(format!(
            "Enter the {label} CLI command or its absolute path."
        )));
    }
    if category_label(&job.category).is_none() {
        return Err(validation("Unsupported file category."));
    }
    let source = resolve_source(&job.source);
    if !source.is_file() {
        return Err(validation(format!(
            "Not a readable file: {}",
            job.source.display()
        )));
    }
    if !job.remote.starts_with('/') || job.remote.split('/').any(|segment| segment == "..") {
        return Err(validation(
            "The remote file path must be absolute and cannot contain '..'.",
        ));
    }
    if job.remote.chars().any(|c| (c as u32) < 32) {
        return Err(validation(
            "The remote file path contains unsupported control characters.",
        ));
    }
    if !EXPIRIES.contains(&job.expires.as_str()) {
        return Err(validation(format!("Unsupported link expiry: {}", job.expires)));
    }

    if provider == PROVIDER_PROTON {
        let (parent, name) = remote_file_parts(&job.remote)?;
        if name == "." || name == ".." || name != name.trim() {
            return Err(validation("The Proton Drive remote file name is invalid."));
        }
        let under_allowed_root = PROTON_REMOTE_ROOTS
            .iter()
            .any(|root| parent == *root || parent.starts_with(&format!("{root}/")));
        if !under_allowed_root {
            return Err(validation(
                "Proton Drive destinations must be under /my-files, /devices, or /shared-with-me.",
            ));
        }
        if job.remote.contains('\\') {
            return Err(validation(
                "Backslashes in Proton Drive remote paths are not supported.",
            ));
        }
    }
    Ok(())
}

/// Convert the app's relative expiry to Proton's ISO 8601 UTC timestamp.
/// `never` omits the option (Ok(None)).
pub fn proton_expiration(expires: &str, now: Option<DateTime<Utc>>) -> Result<Option<String>> {
    if expires == "never" {
        return Ok(None);
    }
    let delta = match expires {
        "1h" => Duration::hours(1),
        "6h" => Duration::hours(6),
        "1d" => Duration::days(1),
        "3d" => Duration::days(3),
        "7d" => Duration::days(7),
        "14d" => Duration::days(14),
        "30d" => Duration::days(30),
        _ => return Err(validation(format!("Unsupported link expiry: {expires}"))),
    };
    let current = now.unwrap_or_else(Utc::now);
    Ok(Some(
        (current + delta).format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    ))
}

/// Build the provider-specific argument arrays without invoking a shell.
///
/// Proton uploads into a parent folder and therefore uses the source
/// basename; `upload_source` supplies the staged hard link/copy when the
/// requested remote basename differs. Calling this directly with a mismatch
/// is rejected rather than silently uploading under the wrong name.
pub fn build_commands(
    job: &ShareJob,
    cli: &str,
    upload_source: Option<&Path>,
    now: Option<DateTime<Utc>>,
) -> Result<Commands> {
    let cli = normalize_cli_command(cli);
    validate_job(job, &cli)?;
    let provider = crate::normalize_provider(&job.provider)?;
    if provider == PROVIDER_FILEN && upload_source.is_some() {
        return Err(validation(
            "upload_source is only used for Proton Drive uploads.",
        ));
    }

    let source = resolve_source(upload_source.unwrap_or(&job.source));

    if provider == PROVIDER_FILEN {
        let upload = vec![
            cli.clone(),
            "--no-input".to_string(),
            "upload".to_string(),
            "--resume".to_string(),
            source.to_string_lossy().into_owned(),
            job.remote.clone(),
        ];
        let link = vec![
            cli,
            "--no-input".to_string(),
            "public-link".to_string(),
            job.remote.clone(),
            "--expires".to_string(),
            job.expires.clone(),
            "--no-password".to_string(),
            if job.downloadable {
                "--download".to_string()
            } else {
                "--no-download".to_string()
            },
        ];
        return Ok(Commands { upload, link });
    }

    if !source.is_file() {
        return Err(validation(format!(
            "Not a readable Proton Drive upload source: {}",
            source.display()
        )));
    }
    let (parent, remote_name) = remote_file_parts(&job.remote)?;
    let source_name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if source_name != remote_name {
        return Err(validation(
            "Proton Drive source basename must match the remote filename; use run_job to prepare a temporary hard link or copy.",
        ));
    }

    let upload = vec![
        cli.clone(),
        "filesystem".to_string(),
        "upload".to_string(),
        "--json".to_string(),
        "--skip-thumbnails".to_string(),
        "--folder-conflict-strategy".to_string(),
        "merge".to_string(),
        "--file-conflict-strategy".to_string(),
        "create-new-revision".to_string(),
        source.to_string_lossy().into_owned(),
        parent,
    ];
    let mut link = vec![
        cli,
        "sharing".to_string(),
        "set-url".to_string(),
        "--json".to_string(),
        "--role".to_string(),
        "viewer".to_string(),
    ];
    if let Some(expiration) = proton_expiration(&job.expires, now)? {
        link.push("--expiration".to_string());
        link.push(expiration);
    }
    link.push(job.remote.clone());
    Ok(Commands { upload, link })
}

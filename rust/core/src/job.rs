//! CLI execution, Proton temporary-name staging, and the upload-then-link job
//! runner, ported from the Python `core.py`. Commands always run as argument
//! arrays without a shell, and a failed upload stops the job before the
//! public-link command.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};

use crate::commands::{build_commands, validate_job};
use crate::paths::{normalize_cli_command, remote_file_parts, resolve_source};
use crate::url::{clean_output, extract_public_url};
use crate::{
    normalize_provider, provider_label, share, Result, ShareJob, ShareResult, DEFAULT_CATEGORY_FOLDERS,
    PROTON_DEFAULT_CATEGORY_FOLDERS, PROVIDER_FILEN, PROVIDER_PROTON,
};

/// Captured result of one CLI invocation (stdout/stderr decoded lossily, like
/// the Python `text=True, errors="replace"`).
#[derive(Debug, Clone)]
pub struct CliOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Injectable runner, so tests never touch real CLIs (the Python `runner`
/// parameter).
pub type Runner<'a> = &'a dyn Fn(&[String]) -> std::io::Result<CliOutput>;

/// The default runner: `subprocess.run` with captured output, stdin devnull,
/// and `NO_COLOR=1` in the environment.
pub fn default_runner(command: &[String]) -> std::io::Result<CliOutput> {
    let output = std::process::Command::new(&command[0])
        .args(&command[1..])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .env("NO_COLOR", "1")
        .output()?;
    Ok(CliOutput {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn last_chars(value: &str, count: usize) -> String {
    value
        .chars()
        .rev()
        .take(count)
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

fn invoke(runner: Runner<'_>, command: &[String], provider: &str) -> Result<String> {
    let completed = runner(command)
        .map_err(|e| share(format!("Could not start {}: {}", command[0], e)))?;
    let output = [completed.stdout.as_str(), completed.stderr.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if completed.code != 0 {
        let action = if command.len() > 2 {
            command[2].as_str()
        } else {
            command[0].as_str()
        };
        let detail = last_chars(clean_output(&output).trim(), 4000);
        return Err(share(format!(
            "{} CLI {} failed with exit code {}.\n{}",
            provider_label(provider),
            action,
            completed.code,
            detail
        )));
    }
    Ok(output)
}

/// Give Proton the requested basename without changing the source file:
/// a temporary hard link, or a copy fallback (the Python `os.link` /
/// `shutil.copy2` staging).
fn stage_proton_source(job: &ShareJob, directory: &Path) -> Result<PathBuf> {
    let (_parent, remote_name) = remote_file_parts(&job.remote)?;
    let source = resolve_source(&job.source);
    let staged = directory.join(&remote_name);
    if std::fs::hard_link(&source, &staged).is_err() {
        std::fs::copy(&source, &staged)
            .map_err(|e| share(format!("Could not prepare the Proton Drive upload: {e}")))?;
    }
    Ok(staged)
}

fn run_prepared_job(
    job: &ShareJob,
    cli: &str,
    runner: Runner<'_>,
    upload_source: Option<&Path>,
    now: Option<DateTime<Utc>>,
) -> Result<ShareResult> {
    let provider = normalize_provider(&job.provider)?;
    let commands = build_commands(job, cli, upload_source, now)?;
    let upload_output = invoke(runner, &commands.upload, &provider)?;
    let link_output = invoke(runner, &commands.link, &provider)?;
    let url = match extract_public_url(&link_output, &provider)? {
        Some(url) => url,
        None => {
            return Err(if provider == PROVIDER_PROTON {
                share("Proton Drive CLI did not return urlAccess.url in its JSON output.")
            } else {
                let detail = last_chars(clean_output(&link_output).trim(), 4000);
                share(format!("Filen CLI did not return a public URL.\n{detail}"))
            });
        }
    };
    let log = if provider == PROVIDER_PROTON {
        // Do not copy the full sharing JSON into the log: it can contain
        // account or existing-link metadata (same reduced summary as Python).
        format!(
            "Proton Drive upload completed for {}\nPublic link created: {}",
            job.remote, url
        )
    } else {
        format!("{}\n{}", upload_output, link_output)
            .trim()
            .to_string()
    };
    Ok(ShareResult { url, log })
}

/// Validate, stage a temporary name for Proton when the remote basename
/// differs, then upload first and create the public link second. A nonzero
/// upload exit raises before any link command runs.
pub fn run_job(
    job: &ShareJob,
    cli: &str,
    runner: Option<Runner<'_>>,
    now: Option<DateTime<Utc>>,
) -> Result<ShareResult> {
    let runner: Runner<'_> = runner.unwrap_or(&default_runner);
    let provider = normalize_provider(&job.provider)?;
    let cli = normalize_cli_command(cli);
    validate_job(job, &cli)?;
    if provider == PROVIDER_PROTON {
        let (_parent, remote_name) = remote_file_parts(&job.remote)?;
        let source = resolve_source(&job.source);
        let source_name = source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if source_name != remote_name {
            let directory = tempfile::Builder::new()
                .prefix("sharedrop-")
                .tempdir()
                .map_err(|e| share(format!("Could not prepare the Proton Drive upload: {e}")))?;
            let staged = stage_proton_source(job, directory.path())?;
            return run_prepared_job(job, &cli, runner, Some(&staged), now);
        }
    }
    run_prepared_job(job, &cli, runner, None, now)
}

/// Default category folders for the selected provider.
pub fn default_category_folders(provider: &str) -> Result<std::collections::HashMap<String, String>> {
    let provider = normalize_provider(provider)?;
    let defaults = if provider == PROVIDER_PROTON {
        PROTON_DEFAULT_CATEGORY_FOLDERS
    } else {
        DEFAULT_CATEGORY_FOLDERS
    };
    Ok(defaults
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect())
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// Find an executable on PATH (the Python `shutil.which` subset).
fn which(executable: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join(executable);
        if is_executable(&candidate) {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

/// Find the selected CLI on PATH, then try the common user install locations
/// (the Python `default_cli_command`).
pub fn default_cli_command(provider: &str) -> Result<String> {
    let provider = normalize_provider(provider)?;
    let executable = if provider == PROVIDER_FILEN {
        "filen"
    } else {
        "proton-drive"
    };
    if let Some(found) = which(executable) {
        return Ok(found);
    }

    let home = crate::paths::home_dir();
    if provider == PROVIDER_FILEN {
        let standard = home.join(".filen-cli").join("bin").join("filen");
        if standard.is_file() {
            return Ok(standard.to_string_lossy().into_owned());
        }
        return Ok("filen".to_string());
    }

    for candidate in [".local/bin/proton-drive", "proton-drive"] {
        let path = home.join(candidate);
        if path.is_file() {
            return Ok(path.to_string_lossy().into_owned());
        }
    }
    Ok("proton-drive".to_string())
}

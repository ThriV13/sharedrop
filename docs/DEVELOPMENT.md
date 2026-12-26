# Development guide

This guide describes the ShareDrop 0.4.0 development draft for contributors and coding agents. It is not evidence that the draft has passed runtime or packaging checks. See `../VERIFICATION.md` for the current status.

## 1. Project overview

ShareDrop is a Linux desktop frontend for two independently authenticated command-line storage providers:

- **Filen.io**, using the established `filen` CLI flow.
- **Proton Drive**, using the documented `proton-drive` CLI flow.

The application selects one local file, classifies it as Photo, Video, or Other, builds a remote destination, asks for confirmation, uploads in a worker thread, creates a public link, and exposes Copy link and Open link actions. It does not bundle either CLI or handle account authentication itself.

The application name and configuration directory remain ShareDrop/ShareDrop for compatibility with earlier versions. It is an unofficial third-party frontend.

## 2. Requirements

- Linux x86_64 or aarch64 for the supplied AppImage build script.
- Python 3.10 or newer for source runs.
- PySide6-Essentials `>=6.8,<7`.
- Git for the recommended GitHub workflow.
- The Filen CLI, Proton Drive CLI, or both, installed and authenticated separately.
- Network access only when installing dependencies or building the AppImage. Normal mocked unit tests do not need provider access.

The runtime dependency is in `requirements.txt`. Build dependencies, including PyInstaller, are in `requirements-build.txt`.

## 3. Source setup

From the repository root:

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
```

Run the application with:

```bash
PYTHONPATH=src python run_sharedrop.py
```

The package can also be started with `PYTHONPATH=src python -m sharedrop`.

Do not commit `.venv/`, local configuration, provider credentials, logs, or build outputs. The supplied `.gitignore` covers the common cases, but contributors must still review the staged diff.

## 4. Architecture

### `src/sharedrop/core.py`

This module contains the non-Qt application logic:

- Provider IDs, labels, default folders, expiry values, and category definitions.
- MIME/extension classification through `detect_file_category`.
- `ShareJob` and `ShareResult` data classes.
- Remote-path and job validation.
- Provider-specific argument-array construction through `build_commands`.
- CLI execution through `subprocess.run` by default, with an injectable runner for tests.
- Filen URL extraction and Proton JSON `urlAccess.url` extraction.
- Proton relative-expiry conversion and temporary hard-link/copy staging.
- `run_job`, which performs upload first and link creation second.

Keeping command construction separate from Qt makes provider behavior testable without a display or a real account.

### `src/sharedrop/app.py`

This module contains the Qt application:

- `ShareDropWindow` owns the selected source, current result, provider selector, tabs, settings widgets, and worker state.
- `create_application` applies the desktop general font and application metadata without a custom style or palette.
- `_current_job` builds and validates a `ShareJob` from the current widgets.
- `_review_and_start` displays the provider-specific confirmation before starting work.
- `_worker_run` calls `run_job` outside the GUI thread and communicates through Qt signals.
- `_save_config` writes settings atomically through a temporary file and restricts its permissions where the filesystem supports `chmod`.
- Activity, clipboard, and browser actions are kept in the GUI layer.

### `tests/`

- `test_core.py` contains 15 general/Filen compatibility tests.
- `test_proton.py` contains 7 Proton tests.
- `test_qt.py` contains 10 offscreen Qt smoke tests.

The counts describe test definitions, not passing results. The current revision has not been executed in the preparation environment.

## 5. Configuration

The default configuration file is:

```text
~/.config/sharedrop/config.json
```

For isolated tests or a portable development run, set `SHAREDROP_CONFIG` to a different file path before starting the application. Do not point it at a credential-bearing file. If the new config file does not exist, the legacy `~/.config/filen-drop/config.json` is read automatically as a fallback, and the legacy `FILEN_DROP_CONFIG` environment variable is still honored.

| Key | Provider | Meaning |
| --- | --- | --- |
| `provider` | Shared | Selected provider: `filen` or `proton`. |
| `cli` | Filen | Filen CLI executable path. |
| `folder` | Filen | Legacy video destination, retained for compatibility. |
| `image_folder` | Filen | Photo destination. |
| `video_folder` | Filen | Current video destination; saved alongside `folder`. |
| `other_folder` | Filen | Other-files destination. |
| `proton_cli` | Proton | Proton Drive CLI executable path. |
| `proton_image_folder` | Proton | Photo destination. |
| `proton_video_folder` | Proton | Video destination. |
| `proton_other_folder` | Proton | Other-files destination. |
| `expires` | Shared | `never`, `1h`, `6h`, `1d`, `3d`, `7d`, `14d`, or `30d`. |
| `downloadable` | Filen only | Filen viewer-download preference; preserved while Proton is selected. |

Default Filen destinations are `/Sharing/Photos`, `/Sharing/Clips`, and `/Sharing/Files`. Default Proton destinations are `/my-files/Sharing/Photos`, `/my-files/Sharing/Clips`, and `/my-files/Sharing/Files`.

When an older configuration has only `folder`, that value is used for Filen videos. Photo and Other receive their defaults. Saving writes both `folder` and `video_folder` so an older ShareDrop version can still read the video destination.

The application stores paths and preferences, not account passwords or session tokens. CLI authentication remains outside the application.

## 6. Execution sequence

1. The user selects a provider and one local file.
2. Qt supplies MIME information; `detect_file_category` applies MIME-first classification with an extension fallback for generic or unknown types.
3. The user can override the category and edit the remote filename.
4. `_current_job` constructs the full remote path and validates the source, CLI path, category, expiry, and provider-specific destination.
5. The confirmation dialog shows the provider, local file, full destination, expiry, conflict behavior, and any Proton staging consequence.
6. Only after confirmation does a worker call `run_job`.
7. `run_job` validates again, constructs argument arrays, and invokes the upload command without a shell.
8. A nonzero upload exit raises `ShareError`; no link command is invoked.
9. After a successful upload, the link command runs and its output is parsed for an allowed public URL.
10. The GUI displays the link and attempts to copy it. Proton records a reduced summary rather than full sharing JSON; Filen retains CLI output for compatibility. Failures are shown in Activity and in an error dialog, so redact logs before sharing them.

For Proton name edits, staging happens inside a temporary directory around the complete operation. The temporary item is removed when the context exits, including exceptional exits.

## 7. Validation commands

Run these from the repository root in an environment with Python and PySide6 available:

```bash
python -m compileall -q src tests run_sharedrop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -v
```

To run one module while developing:

```bash
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest tests.test_proton -v
```

If `tests` is not importable as a package in the chosen Python environment, use discovery with a pattern instead:

```bash
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -p 'test_proton.py' -v
```

The Qt tests set `QT_QPA_PLATFORM=offscreen` themselves, but setting it explicitly is useful for consistent logs. Offscreen tests do not prove native Plasma integration, real drag-and-drop, clipboard behavior, or visual layout.

### Required manual checks

- Source launch and packaged AppImage launch.
- Plasma colors, icons, widget style, spacing, and general system font, including a large-font session.
- One-file drag-and-drop and file browsing.
- Photo, Video, Other, ambiguous MIME types, and manual category override.
- Independent provider settings and legacy Filen configuration migration.
- Full destination and public-sharing warning before confirmation.
- Remote-name editing without local rename; Proton temporary-file cleanup after success and failure.
- Expiration, same-name conflicts, missing parents, and existing Proton link settings.
- Copy link, Open link, Copy log, and Clear log.
- Failed upload with proof that no link command follows.
- Real non-sensitive Filen and Proton uploads only with explicit approval.

Record the results in `VERIFICATION.md`; do not overwrite unrun items with assumed passes.

## 8. AppImage build

On the target Linux machine, with network access:

```bash
bash build-appimage.sh
```

The script creates a clean `.build/venv`, installs `requirements-build.txt`, runs compilation and all tests, builds a one-file PyInstaller executable, assembles an AppDir, runs `appimagetool`, extracts the result for archive checks, and only then replaces the architecture-specific file in `dist/`.

Invoking through `bash` avoids depending on an executable bit that may be lost when source files are copied. The script installs `AppRun` with mode `0755` inside the AppDir.

A successful archive check is not a successful GUI or provider test. Test the packaged application manually before publishing a release.

## 9. Troubleshooting

### `PySide6` or Qt platform plugin errors

Confirm that the virtual environment is active and that `requirements.txt` was installed for the same Python interpreter used to launch the app. For headless tests, use `QT_QPA_PLATFORM=offscreen`. For a packaged KDE application, `create_application` in `src/sharedrop/app.py` automatically prefers the system KDE platform theme under Plasma when a compatible system Qt 6 is present (added via `QCoreApplication.addLibraryPath`, because PyInstaller's runtime hook overwrites `QT_PLUGIN_PATH`); Qt refuses plugins built for a different Qt version, so other systems keep the bundled look.

### CLI not found

Set the provider-specific executable path in Settings or place the CLI on `PATH`. Filen discovery checks `filen`, then `~/.filen-cli/bin/filen`. Proton discovery checks `proton-drive`, then `~/.local/bin/proton-drive` and `~/proton-drive`.

### Authentication errors

Authenticate the relevant CLI outside ShareDrop. Proton's documented command is `proton-drive auth login`. Do not paste credentials into the application, issues, or agent prompts.

### Proton destination rejected

Use an absolute destination under `/my-files`, `/devices`, or `/shared-with-me`, and create the parent folder with the Proton CLI or Proton Drive first. The app intentionally does not invent a folder-creation step.

### Proton edited name fails before upload

Check that the requested basename is valid and that the temporary directory is writable. The implementation tries a hard link first and `shutil.copy2` second. Large files may require enough free space for the copy fallback.

### Missing public URL

Check the CLI version and its JSON output using a non-sensitive test item. Proton output is expected to contain `urlAccess.url` on an allowed `https://drive.proton.me/urls/...` address. Do not post sharing JSON publicly because it can contain account or existing-link metadata.

## 10. Release checklist

Before tagging a release:

- Choose and add a license appropriate for the repository.
- Complete the manual KDE and provider matrix in `VERIFICATION.md`.
- Run compilation and all automated tests from a clean checkout.
- Build and manually test the AppImage on the target architecture.
- Review all tracked files for personal paths, credentials, tokens, logs, and private infrastructure details.
- Update the version, README, and verification notes together.
- Create release notes that distinguish automated, manual, and unrun checks.
- Publish only the artifacts that were actually built and verified.

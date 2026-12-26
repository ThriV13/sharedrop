# AGENTS.md

Project-local instructions for coding agents working on ShareDrop. This is ordinary Markdown for agents that support the [AGENTS.md format](https://agents.md/). Explicit instructions from the user take precedence over this file.

## Current status

ShareDrop 0.4.0 is a **development draft**, not a verified release. Compilation, the unit tests, and the AppImage build were run on the maintainer's machine on 2026-12-26 (see `VERIFICATION.md`); GUI launch on a real display and real provider operations remain unverified for this revision. Never turn an unrun check into a claimed pass. Read `VERIFICATION.md` before reporting status.

## Read before changing code

1. `README.md` for the user-facing behavior.
2. `docs/DEVELOPMENT.md` for architecture and local workflows.
3. `docs/PROVIDERS.md` for the CLI contracts and provider differences.
4. `VERIFICATION.md` for the current validation gaps.
5. `CONTRIBUTING.md` and `SECURITY.md` before preparing a pull request or public repository.

## Product invariants

Preserve these behaviors unless the user explicitly requests a change:

- Use PySide6 / Qt 6 on KDE Plasma with standard widgets and the desktop general font. Do not force a style, palette, stylesheet, font family, or font size.
- Keep the simple **Share**, **Settings**, and **Activity** tabs.
- Accept one local file at a time. Review the file, category, provider, destination, and public-sharing consequences before any upload.
- Require explicit confirmation before upload and public-link creation.
- Keep the editable public filename remote-only. Never rename the local source file.
- Invoke CLIs with argument arrays and no shell. Do not concatenate shell command strings.
- Stop immediately after a failed upload; do not attempt the public-link command.
- Retain the same-name replacement warning for Filen and the provider-specific conflict explanation for Proton Drive.
- Provide Copy link and Open link actions after success.
- Preserve compatibility with the legacy `~/.config/filen-drop/config.json` through automatic fallback (new default: `~/.config/sharedrop/config.json`; `FILEN_DROP_CONFIG` remains honored), including the legacy Filen `folder` video destination and the existing Filen CLI flow.
- Keep Filen and Proton settings independent. The selected provider may be shared persistent state; provider-specific CLI paths and folders may not overwrite one another.

## Repository map

- `src/sharedrop/core.py`: provider-independent job model, validation, category detection, command construction, CLI execution, URL extraction, and Proton temporary-name staging.
- `src/sharedrop/app.py`: Qt widgets, provider selector, settings persistence, review/confirmation, worker thread, activity log, and clipboard/browser actions.
- `tests/test_core.py`: general and Filen compatibility tests.
- `tests/test_proton.py`: Proton command, expiration, URL, staging, and failure tests.
- `tests/test_qt.py`: offscreen Qt smoke tests and provider-switching tests.
- `packaging/`: AppRun, desktop entry, and icon used by the AppImage script.
- `build-appimage.sh`: clean build, compilation, tests, PyInstaller, and AppImage assembly.
- `docs/`: development, provider, and verification documentation.

## Local setup and checks

Run commands from the repository root. Use a virtual environment and do not install packages globally.

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
python -m compileall -q src tests run_sharedrop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -v
```

For a source run:

```bash
PYTHONPATH=src python run_sharedrop.py
```

For a package build on a Linux machine with network access:

```bash
bash build-appimage.sh
```

The build script installs build dependencies, so do not run it in an offline or shared environment without authorization. It creates `.build/` and `dist/`; both are ignored by Git.

If native execution is unavailable, perform only safe static inspection and report exactly which checks remain unrun. Do not substitute a text search for Python compilation or a Qt test result.

## Provider rules

### Filen.io

Keep the established argument order unless the installed CLI documentation and tests are updated together:

```text
filen --no-input upload --resume <source> <remote>
filen --no-input public-link <remote> --expires <value> --no-password <--download|--no-download>
```

The default folders are `/Sharing/Photos`, `/Sharing/Clips`, and `/Sharing/Files`. A legacy custom `folder` value remains the video destination. Do not add an unverified folder-creation command.

### Proton Drive

The draft uses:

```text
proton-drive filesystem upload --json --skip-thumbnails --folder-conflict-strategy merge --file-conflict-strategy create-new-revision <source> <parent>
proton-drive sharing set-url --json --role viewer [--expiration <ISO-8601-UTC>] <remote>
```

Proton takes the remote basename from the local source and uploads into a parent folder. If the requested remote basename differs, `run_job` must stage a temporary hard link or copy and remove it afterward. Direct command construction with a mismatched basename must fail rather than upload under the wrong name.

Destinations must be under `/my-files`, `/devices`, or `/shared-with-me`. Parent folders must already exist. Relative expiries become ISO 8601 UTC timestamps; `never` omits `--expiration`. Proton creates a viewer link and has no documented equivalent to Filen's `--no-download` option. Do not promise download prevention or identical handling of existing Proton link passwords and expirations.

See `docs/PROVIDERS.md` and the official references before changing these commands.

## Security and scope

- Never print, save, commit, or transmit passwords, API keys, session tokens, credential-bearing configuration, environment dumps, or private server details.
- Do not put credentials in command-line arguments, issue reports, test fixtures, logs, or documentation.
- Use non-sensitive dummy files and mocked runners for automated tests. Real uploads and public links require explicit user approval and a separate manual test plan.
- Do not start, restart, reconfigure, or clean up the user's server-side Filen or homelab services for this desktop project.
- Do not add a shell invocation, disable validation, or weaken the public-sharing confirmation to make a test pass.
- Review ignored files and the staged diff before every commit. Do not use `git add -f` to bypass a sensitive-file ignore rule.

## Definition of done

For every code change:

1. Keep the change scoped and update or add focused tests.
2. Run compilation and the full core/offscreen Qt suite when native execution is available.
3. Run relevant manual checks on KDE Plasma, including system-font and theme behavior.
4. For provider changes, test both success and failure with non-sensitive files and verify that no link command follows a failed upload.
5. Update README, provider documentation, and `VERIFICATION.md` when behavior or validation status changes.
6. Report commands actually run, their results, and every check that remains unrun. Do not claim packaging or real provider verification without evidence.

## Agent task handoff template

Copy this into a new agent session and fill in the brackets:

```text
Read AGENTS.md, README.md, docs/DEVELOPMENT.md, docs/PROVIDERS.md, and VERIFICATION.md.
Goal: [one scoped outcome].
Acceptance criteria: [observable behavior and required tests].
Constraints: preserve the product invariants and security rules in AGENTS.md.
Work on a new branch named agent/[short-task].
Do not use real credentials, real uploads, or server-side changes.
Run [compilation/tests] if the environment supports them; otherwise list them as unrun.
Update documentation and VERIFICATION.md if behavior or status changes.
Return a concise summary of files changed, commands run, results, and remaining manual checks.
```

# AGENTS.md

Project-local instructions for coding agents working on ShareDrop. This is ordinary Markdown for agents that support the [AGENTS.md format](https://agents.md/). Explicit instructions from the user take precedence over this file.

## Current status

- The **Rust app** (`rust/`, cxx-qt 0.10 + QML/QtQuick, system Qt 6) is the primary application as of the 1.0 release line. Milestones M1 (core logic), M2 (config), M3 (full QML GUI: drag-and-drop, automatic file-type detection with manual override, settings grouped per provider, activity log, window icon) are implemented and tested headlessly. The Python app (`src/`) remains as the reference implementation and legacy 0.4.0 line.
- Status is a **development draft until the maintainer confirms a real upload** through the Rust GUI. Never turn an unrun check into a claimed pass. Read `VERIFICATION.md` before reporting status; it records exactly what has and has not been executed.
- Packaging for the Rust app (AppImage with bundled Qt, Arch PKGBUILD, deb, rpm, flatpak, GitHub Actions CI) is defined in `docs/PACKAGING.md`; CI workflows may be authored but not yet run — check `VERIFICATION.md` for their actual status.

## Read before changing code

1. `README.md` for the user-facing behavior.
2. `docs/DEVELOPMENT.md` for architecture and local workflows.
3. `docs/PROVIDERS.md` for the CLI contracts and provider differences.
4. `docs/PACKAGING.md` for release formats and the release process.
5. `VERIFICATION.md` for the current validation gaps.
6. `CONTRIBUTING.md` and `SECURITY.md` before preparing a pull request or public repository.

## Product invariants

Preserve these behaviors unless the user explicitly requests a change:

- Never remove or weaken the **AI disclaimer** section in README.md (maintainer request 2026-12-27): the app was made basically entirely by AI to fulfill the maintainer's own sharing need, it is only a GUI for the existing Filen/Proton CLIs, and everything made this way should remain free and open source (GPL v3).
- Use Qt 6 on KDE Plasma with standard controls and the desktop general font. Do not force a style, palette, stylesheet, font family, or font size. Theme integration goes through the Qt API (platform theme + system plugin/QML import paths in `rust/gui/src/main.rs`, mirroring the Python `_prefer_system_kde_theme`), never through forced styling.
- Keep the simple **Share**, **Settings**, and **Activity** tabs.
- Accept one local file at a time (drag-and-drop takes the first dropped URL). Review the file, category, provider, destination, and public-sharing consequences before any upload.
- File type is detected automatically ("Automatic (detect)") with a manual Image/Video/Other override; the detected and manual types are shown side by side.
- Upload confirmation (maintainer request 2026-12-27, popup-only refinement same day): clicking **Upload & Share** in the app uploads directly, no dialog. Launches **with a file argument** (Dolphin Share submenu via the Purpose plugin, Open With, or a file forwarded by another instance) load the file and show **only a standalone confirmation popup** (`confirmWindow`, a separate top-level `Window` in main.qml) — the main window stays hidden for a seamless share flow; external launches always require confirmation. Confirming hides the popup and uploads in the background (tray icon tracks progress; notification + green tray on completion). Cancelling a **fresh launch** (process started solely for the file, `externalFreshLaunch`) quits the app; cancelling a **forwarded** file just closes the popup and the running app keeps going. The initial window visibility binding (`visible: (!startBackground && !startWithFile) || !trayIcon.available`) keeps the main window hidden for file launches; `startWithFile` mirrors the C++ `sharedrop_startup_file()` rule (first non-`--` argument) because `controller.startup_file` is only set in `initialize()`, after the binding first evaluates. The dialog text shows provider, destination, and expiry.
- Keep the editable public filename remote-only. Never rename the local source file.
- Invoke CLIs with argument arrays and no shell. Do not concatenate shell command strings.
- Stop immediately after a failed upload; do not attempt the public-link command.
- Retain the same-name replacement warning for Filen and the provider-specific conflict explanation for Proton Drive.
- Provide Copy link and Open link actions after success.
- Preserve compatibility with the legacy `~/.config/filen-drop/config.json` through automatic fallback (new default: `~/.config/sharedrop/config.json`; `FILEN_DROP_CONFIG` and `SHAREDROP_CONFIG` remain honored), including the legacy Filen `folder` video destination and the existing Filen CLI flow.
- Keep provider settings independent and grouped per provider in Settings, so future providers can be added as new groups. The selected provider may be shared persistent state; provider-specific CLI paths and folders may not overwrite one another.
- Tray icon (Qt.labs.platform `SystemTrayIcon`), three color states via `icon.source` qrc resources: blue idle (`packaging/sharedrop.svg`), orange while uploading (`sharedrop-active.svg`), green when a finished link is ready to copy (`sharedrop-success.svg`, = `linkPendingCopy` armed). Closing the window hides to the tray when a tray is available (otherwise closing quits). Upload completion shows a notification whose click copies the share link to the clipboard (via the `copyToClipboard` invokable -> C++ helper), never opens the app. After a successful upload the FIRST tray click also copies the link (`linkPendingCopy` state, armed by the watched result_url, consumed by any copy — which returns the icon to blue — and disarmed by a new upload); later tray clicks open the window. Right-click (Context) only opens the menu (Open/Quit). Autostart checkbox writes `~/.config/autostart/sharedrop.desktop` (core `autostart` module, `SHAREDROP_AUTOSTART_DIR` env override for tests) launching with `--background` (window hidden unless no tray is available).

## Repository map

- `rust/core/` (`sharedrop-core`): Qt-free port of the provider logic — category detection, validation, command construction, URL extraction, Proton staging, `run_job`, config load/save, freedesktop autostart entry management (`autostart.rs`). 35 tests.
- `rust/gui/` (`sharedrop-gui`): cxx-qt QML application. `src/main.rs` (app entry — **QApplication** via the C++ helper, required so the tray context menu (QMenu) works; Plasma theme integration, window icon, single-instance guard), `src/controller.rs` (QObject bridge to QML: properties + `initialize`/`saveSettings`/`savePreferences`/`setAutostart`/`copyToClipboard`/`setSourceUrl`/`setSourcePath`/`takePendingFile`/`startUpload` invokables, background worker thread), `qml/main.qml` (all three tabs + tray icon + notifications + external-file handling + headless self-tests), `build.rs` (QML module + qrc icon resources + Qt6Widgets/Qt6Network links), `include/iconhelper.h` (C++ helpers: window icon, clipboard copy, QApplication construction, single-instance guard with file forwarding, startup-file parsing), `resources.qrc` (embeds `packaging/sharedrop.svg` + `sharedrop-active.svg` + `sharedrop-success.svg`).
- `src/sharedrop/` + `tests/`: Python reference implementation (35 tests) and its tests.
- `packaging/`: AppRun, desktop entry, icon shared by all formats. `packaging/purpose/`: KDE Purpose plugin (adds ShareDrop to Dolphin's existing Share submenu) — `sharedropplugin.cpp` + `sharedropplugin.json` (metadata embedded at compile time), `CMakeLists.txt`, `plugintest.cpp` (headless load/behavior test). `packaging/rust/`: PKGBUILD, deb/rpm/flatpak packaging files.
- `build-appimage.sh`: Python AppImage build. `build-rust-appimage.sh`: Rust AppImage build (manual Qt bundling — linuxdeployqt refuses glibc>2.35 hosts; the script prints the bundle's glibc floor).
- `.github/workflows/`: CI release workflows (see `docs/PACKAGING.md`).
- `docs/`: development, provider, packaging, and verification documentation.

## Local setup and checks

### Python (reference implementation)

```bash
python3 -m compileall -q src tests run_sharedrop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python3 -m unittest discover -s tests -v
PYTHONPATH=src python3 run_sharedrop.py   # source run
bash build-appimage.sh                    # Python AppImage (network required)
```

### Rust (primary app)

```bash
cd rust
cargo test -p sharedrop-core                       # 35 core/config/proton/autostart tests
cargo build -p sharedrop-gui                       # debug GUI binary
cargo build --release -p sharedrop-gui             # release binary
./target/debug/sharedrop-gui                       # run the app
./target/debug/sharedrop-gui --background         # start hidden (tray only)
bash ../build-rust-appimage.sh                     # Qt-bundled AppImage (network required)
```

Headless GUI self-tests (no real CLI, no network, temp config only — always point `SHAREDROP_CONFIG` at a pre-seeded `{}` temp file so the legacy-config fallback cannot read the maintainer's real config):

```bash
cd rust
echo '{}' > /tmp/sd-cfg.json
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1 \
  SHAREDROP_CONFIG=/tmp/sd-cfg.json ./target/debug/sharedrop-gui --selftest-validation
# also: --selftest-worker (needs /tmp/sharedrop-selftest-file.txt to exist),
#       --selftest-settings, --selftest-load,
#       --selftest-autostart (also set SHAREDROP_AUTOSTART_DIR to a temp dir
#       so the real ~/.config/autostart is never touched),
#       --selftest-trayclick (simulates the post-upload tray click state
#       machine: first click copies, second opens the window; asserts the
#       orange/green/blue icon states),
#       --selftest-external (simulates a context-menu launch: file loaded,
#       remote name prefilled, confirmation dialog open)
# plain boot check: run without arguments under `timeout 25`; exit 124 + empty
# log means the QML loaded cleanly. Always set SHAREDROP_INSTANCE_SUFFIX (see
# the single-instance quirk below) so tests do not collide with a running
# desktop instance.
```

## Environment quirks (maintainer machine and agent sandbox)

- Prefix Python/Qt/cargo commands with `env -u LD_LIBRARY_PATH`: the agent sandbox injects an old `libstdc++` that breaks Qt/PySide6 imports. This is a sandbox quirk, not a project issue.
- Invoke `/usr/bin/cargo` directly (repo Rust 1.101). Never let cargo fall through to a rustup proxy — a proxy corrupted the maintainer's toolchain earlier. Do not attempt rustup repairs from the sandbox.
- The system Qt routes its log messages away from non-TTY stderr in the sandbox, so QML errors and `console.log` are invisible unless `QT_FORCE_STDERR_LOGGING=1` is set. Always set it when boot-testing; an "empty log" without it proves nothing.
- The shell is zsh with a Polish locale: no word splitting of unquoted variables, `PIPESTATUS` exists, error messages may be Polish.
- The desktop app stages `write_file`/`edit` results as `.tmp` files that land asynchronously; verify with `ls`/`grep` after a short sleep before building.
- Qt resources are zstd-compressed in the binary: `strings`/`grep` cannot find QML source in it. Resource *names* are UTF-16. Verify embedding by booting with logging forced, not by string search.
- cxx-qt-build tracks `.qml` and `.qrc` changes: QML-only edits trigger a rebuild (~5 s); bridge (`.rs`) changes regenerate C++ and take minutes.
- The app uses **QApplication** (QtWidgets), constructed by `sharedrop_create_application` in `include/iconhelper.h` — a plain QGuiApplication aborts when the tray context menu (QMenu) is created. `build.rs` links `Qt6Widgets` and `Qt6Network` (single-instance guard); the AppImage script bundles both automatically via `ldd`; the PKGBUILD `depends` already covers them through `qt6-base`. Qt.labs.platform QML types live in `/usr/lib/qt6/qml/Qt/labs/platform/` (import as `import Qt.labs.platform 1.1 as Labs`); `icon.source` accepts `qrc:/...` URLs (documented Qt form).
- **Single instance**: `sharedrop_ensure_single_instance` (iconhelper.h) — the first process holds a `QLockFile` in the runtime dir and listens on a per-UID `QLocalServer` socket; later launches connect, send "show", and exit 0. The primary shows/raises all windows on connection (logs "ShareDrop: show request from another instance"). EXCEPTION: when the message carries a file path (context-menu launch), the primary logs "ShareDrop: file forward from another instance" and does NOT raise any window — QML's polling timer picks up the path via `takePendingFile()` and shows only the confirmation popup. Stale locks/sockets from killed processes are recovered automatically (QLockFile PID check + removeServer). Test with two processes: second must exit 0 quickly and the first must log the show request. **Always set `SHAREDROP_INSTANCE_SUFFIX` (e.g. `agent-test`) when running the app headlessly** — the lock/socket are per-UID, so without the override a test run collides with the maintainer's running desktop instance (the test process then forwards "show" and exits 0, which looks like a boot failure).
- **Purpose plugin** (`packaging/purpose/`): a native KF6 C++ plugin so ShareDrop appears in Dolphin's EXISTING Share submenu — a KIO servicemenu creates a separate submenu (maintainer rejected that, 2026-12-27). Key facts learned the hard way: Purpose instantiates plugins via `KPluginFactory::instantiatePlugin<QObject>(metaData, ...)` + `dynamic_cast<Purpose::PluginBase*>` (upstream `src/configuration.cpp`); a test using `factory->create<Purpose::PluginBase>()` fails because `create<T>()` looks up by T's class name. `KJob::autoDelete` defaults to true — the job deletes itself on `emitResult()`, so tests must call `setAutoDelete(false)` before deleting manually. The plugin JSON is embedded at compile time by moc (`K_PLUGIN_FACTORY_WITH_JSON` FILE directive, JSON next to the .cpp); install with target `PREFIX ""` (no lib) to `${CMAKE_INSTALL_LIBDIR}/qt6/plugins/kf6/purpose`. Use per-framework `find_package(KF6Purpose)` / `find_package(KF6CoreAddons)` (no ECM module path needed). The plugin launches `sharedrop` found on PATH — in tests ALWAYS prepend a dir with a `sharedrop` symlink to the dev binary, never let a test launch the maintainer's installed `/usr/bin/sharedrop` on the real display. The AppImage cannot ship the plugin (Dolphin loads plugins from system dirs only).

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

## Release process (see docs/PACKAGING.md for details)

1. Confirm the maintainer has done a real upload test through the app being released; record it in `VERIFICATION.md`.
2. Bump the version in `rust/Cargo.toml` (workspace) and `rust/gui/Cargo.toml` (and Python version strings if the Python app is released too).
3. Update `VERIFICATION.md` and the changelog/release notes with actual evidence; list every unrun check.
4. Run both test suites and the GUI self-tests; build the AppImage with `bash build-rust-appimage.sh` and boot-test it offscreen with `QT_FORCE_STDERR_LOGGING=1`.
5. Commit, then tag `vX.Y.Z` and push the tag — the CI workflow (`.github/workflows/`) builds the release assets on native runners.
6. Create the GitHub release with `gh release create vX.Y.Z ...` (full release, not pre-release, only when the maintainer says so), attach the verified AppImage, and let CI attach the rest. Review the staged diff before every commit; never commit credentials, `*.spec` PyInstaller artifacts, or `.qmlls.ini` (absolute paths).

## Security and scope

- Never print, save, commit, or transmit passwords, API keys, session tokens, credential-bearing configuration, environment dumps, or private server details.
- Do not put credentials in command-line arguments, issue reports, test fixtures, logs, or documentation.
- Use non-sensitive dummy files and mocked runners for automated tests. Real uploads and public links require explicit user approval and a separate manual test plan — the maintainer performs them, never the agent.
- Do not start, restart, reconfigure, or clean up the user's server-side Filen or homelab services for this desktop project.
- Do not add a shell invocation, disable validation, or weaken the public-sharing confirmation to make a test pass.
- Review ignored files and the staged diff before every commit. Do not use `git add -f` to bypass a sensitive-file ignore rule.

## Definition of done

For every code change:

1. Keep the change scoped and update or add focused tests.
2. Run compilation and the full suites when native execution is available: Python 35 tests, Rust 30 core tests, and the GUI self-tests for GUI changes.
3. Run relevant manual checks on KDE Plasma, including system-font and theme behavior (the maintainer does the real-display checks).
4. For provider changes, test both success and failure with non-sensitive files and verify that no link command follows a failed upload.
5. Update README, provider/packaging documentation, and `VERIFICATION.md` when behavior or validation status changes.
6. Report commands actually run, their results, and every check that remains unrun. Do not claim packaging, CI, or real provider verification without evidence.

## Agent task handoff template

Copy this into a new agent session and fill in the brackets:

```text
Read AGENTS.md, README.md, docs/DEVELOPMENT.md, docs/PROVIDERS.md, docs/PACKAGING.md, and VERIFICATION.md.
Goal: [one scoped outcome].
Acceptance criteria: [observable behavior and required tests].
Constraints: preserve the product invariants and security rules in AGENTS.md;
note the environment quirks section (env -u LD_LIBRARY_PATH, /usr/bin/cargo,
QT_FORCE_STDERR_LOGGING=1 for Qt log visibility).
Work on the maintainer's checkout; commit with the required Mistral Vibe trailer.
Do not use real credentials, real uploads, or server-side changes.
Run [compilation/tests/self-tests] if the environment supports them; otherwise list them as unrun.
Update documentation and VERIFICATION.md if behavior or status changes.
Return a concise summary of files changed, commands run, results, and remaining manual checks.
```

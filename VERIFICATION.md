# Verification status

## ShareDrop 0.4.0 development draft

Date: 2026-12-26.

This revision contains the Filen.io/Proton Drive provider selector, independent provider settings, Proton command construction, JSON public-link parsing, ISO UTC expiration conversion, temporary-name staging, and the original Filen compatibility flow. It also contains GitHub, contributor, security, development, provider, and coding-agent documentation.

**This is not a verified release.**

## Evidence available

- Source and documentation files were inspected with lightweight file/text tools.
- The test files define 15 general/Filen tests, 7 Proton tests, and 10 offscreen Qt tests. These counts describe definitions, not passing results.
- Official Proton Drive CLI references were consulted for upload arguments, conflict strategies, path roots, sharing options, JSON output, and authentication.
- Official GitHub CLI and AGENTS.md references were consulted for the publishing and agent-workflow instructions.
- Lightweight checks found no conflict markers or duplicate future imports in the checked Python files.
- A source ZIP was assembled with lightweight tooling for the download handoff. Its structure, entry names, CRCs, and embedded file bytes were checked programmatically.

These checks do not establish Python syntax, Qt API compatibility, runtime behavior, or AppImage integrity. The source ZIP check covers only the handoff archive's structure and contents.

## Evidence recorded 2026-12-26 (maintainer machine, agent session)

Native execution was available on the maintainer's x86_64 machine (Python 3.14.10, PySide6 6.12.1 from system site-packages). Commands ran with `LD_LIBRARY_PATH` cleared because the agent sandbox injects an older `libstdc++` that breaks the PySide6 import; that is an environment quirk, not a project issue.

- `python3 -m compileall -q src tests run_filen_drop.py` — exit 0, no errors. First run on a `/tmp` copy to keep the source tree free of `__pycache__`; the build script re-ran it in place.
- `QT_QPA_PLATFORM=offscreen PYTHONPATH=src python3 -m unittest discover -s tests -v` — **Ran 32 tests, OK** (15 core + 7 Proton + 10 offscreen Qt), exit 0.
- `bash build-appimage.sh` — exit 0. The script created a clean `.build/venv`, installed `requirements-build.txt`, re-ran compilation and all 32 tests (passing), built the one-file PyInstaller executable, assembled the AppDir, downloaded appimagetool (continuous build 370), and produced `dist/FilenDrop-x86_64.AppImage` (83,229,176 bytes, SHA-256 `34fb5e817645fb67b3f481b3ff5b14ed790d1ea9212b75e037a614ff240821c4`). Its extraction check passed (`AppRun` and `usr/bin/filen-drop` executable).
- Offscreen boot smoke test of the packaged AppImage (`QT_QPA_PLATFORM=offscreen`, `FILEN_DROP_CONFIG` pointed at a temp file, 20 s timeout): the application started, built its UI, and ran until the timeout killed it (exit 124) with no error output. No config file was written.
- Clean-checkout run: a fresh `git clone` of `origin/main` (`b79aa33`) was made to `/tmp/filen-drop-clean`; `python3 -m compileall -q src tests run_filen_drop.py` exited 0 and `QT_QPA_PLATFORM=offscreen PYTHONPATH=src python3 -m unittest discover -s tests` reported **Ran 32 tests, OK** (same environment as above).
- Maintainer desktop test (2026-12-26): the packaged AppImage was used on the maintainer's desktop, including a **real Filen.io upload and public-link creation with a non-sensitive file**. Real Proton Drive operations were not tested.
- License decision (2026-12-26): the maintainer chose **GPL-3.0**; the canonical license text was added as `LICENSE` at the repository root.
- Release (2026-12-26): `v0.4.0` was tagged and published as a GitHub **pre-release** on `ThriV13/sharedrop` with `FilenDrop-x86_64.AppImage` attached, at the maintainer's explicit request while the items below remain unrun; the release notes list them.
- Rename (2026-12-26): the application was renamed FilenDrop → ShareDrop across source, tests, packaging, and docs. The config default moved to `~/.config/sharedrop/config.json` with automatic fallback to the legacy `~/.config/filen-drop/config.json` (`FILEN_DROP_CONFIG` is still honored); 3 config-fallback tests were added, so the suite is now 35 tests, all passing; the change was pushed to `main` without a new tag.
- Rebuilds (2026-12-26): `bash build-appimage.sh` was re-executed after the rename and again after the Plasma theme fix, both exit 0, producing `dist/ShareDrop-x86_64.AppImage` (archive-verified each time).
- Plasma theme fix (2026-12-26): the maintainer reported the v0.4.0 AppImage did not follow the Plasma theme. Root cause: the bundled Qt has no KDE platform-theme plugin, and PyInstaller's PySide6 runtime hook overwrites `QT_PLUGIN_PATH`, so environment-based fixes cannot work inside the frozen app. Fix: `create_application` in `src/sharedrop/app.py` adds the system plugin directory via `QCoreApplication.addLibraryPath` and defaults `QT_QPA_PLATFORMTHEME=kde` under Plasma when `KDEPlasmaPlatformTheme6.so` exists; no style, palette, or stylesheet is forced. Verified on the rebuilt AppImage with `QT_DEBUG_PLUGINS=1`: under a KDE session the log shows `/usr/lib/qt6/plugins/platformthemes/KDEPlasmaPlatformTheme6.so` loaded; under a simulated GNOME session the system path is not used. An earlier headless run with the same Qt wheel rendered the maintainer's theme (darkly style, window `#181715`, Plus Jakarta Sans). Visual confirmation on a real display: the maintainer confirmed on 2026-12-26 that the rebuilt AppImage now follows the Plasma theme.
- Rust port milestone 1 (2026-12-26): the `rust/` workspace contains the `sharedrop-core` crate, a Qt-free port of the Python core logic (category detection, path validation, command construction for both providers, URL extraction, Proton staging, `run_job`, CLI discovery). All 22 ported tests pass (`cargo test`: 15 core + 7 Proton, 0 failed) with the Arch repo rust 1.101.0. The cxx-qt GUI and packaging milestones remain; the Python app stays the reference implementation.
- Rust port milestone 2 (2026-12-26): the `config` module ports the Python config handling — `SHAREDROP_CONFIG`/legacy `FILEN_DROP_CONFIG` env overrides, new path with legacy file fallback, Python-compatible field fallbacks (legacy `folder` → video destination, invalid provider/expiry defaults), and atomic mode-0600 saves. 8 new tests pass; the suite is now 30 tests, all passing (`cargo test`).
- Rust port milestone 3, GUI foundation (2026-12-27): the `sharedrop-gui` crate is a cxx-qt 0.10 / QtQuick (QML) application linking the system Qt 6.12.1. `build.rs` registers the QML module `com.sharedrop.app` (`qml/main.qml`); `src/main.rs` runs `QGuiApplication` + `QQmlApplicationEngine` and defaults `QT_QPA_PLATFORMTHEME=kde` under Plasma (same approach as the Python theme fix; no style, palette, or stylesheet is forced); `src/controller.rs` exposes a `Controller` QObject to QML (provider, source_path, remote_name, status_text, result_url, running properties plus a stub `startUpload` invokable); `qml/main.qml` shows the Share/Settings/Activity tabs bound to the controller. `env -u LD_LIBRARY_PATH /usr/bin/cargo build -p sharedrop-gui` exits 0 (one expected warning: `sharedrop-core` is not yet wired into the GUI). An offscreen boot test ran until the timeout (exit 124) with empty output, but that conclusion was later found unreliable: the system Qt routes its log messages away from non-TTY stderr in the agent sandbox, so QML errors were invisible at that point (see the full-UI bullet below); the foundation boot result is superseded by the full-UI verification. Both suites re-run after the change: Rust 30/30 and Python 35/35 passing. The full QML UI, the background upload worker, and Rust packaging remain; the Python app stays the reference implementation.
- Rust port milestone 3, full QML UI (2026-12-27): `src/controller.rs` now wires the UI to `sharedrop-core` — `initialize` (config load into properties), `saveSettings` (atomic mode-0600 save), `setSourceUrl` (FileDialog URL to local path, category detection via `detect_file_category`, editable remote-name prefill; the local file is never renamed), and `startUpload` (UI-thread pre-flight via `validate_job`, so no CLI is invoked on validation failure, then a background thread running `run_job` with the default argument-array runner, the outcome queued back onto the Qt event loop via `cxx_qt::Threading`). `qml/main.qml` implements the Share tab (file picker, provider/category/expiry selectors, remote-name field, destination preview, Filen same-name replacement and Proton conflict notes, Filen-only download checkbox, Upload & Share button guarded by a confirmation dialog, progress indicator, result link with Copy/Open), the Settings tab (both providers' CLI paths and category folders, config path display, save button), and the Activity tab (log with Copy/Clear). Copy uses `TextField.selectAll()` + `copy()` because the system Qt 6.12 `Qt.labs.platform` module exports no `Clipboard` type. Verified with `env -u LD_LIBRARY_PATH /usr/bin/cargo build -p sharedrop-gui` (exit 0, no warnings) and five headless self-tests run offscreen (`QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software`, plus `QT_FORCE_STDERR_LOGGING=1` so the system Qt's log messages are visible in the sandbox, and `SHAREDROP_CONFIG` pointing at a pre-seeded `{}` temp file): plain boot exit 124 with an empty log; `--selftest-validation` exit 0 (status "Not a readable file: ...", no CLI invoked); `--selftest-worker` exit 0 (the background thread ran `run_job` against `/bin/true` — no real CLI, no network — and the expected "Filen CLI did not return a public URL." failure was queued back to the UI); `--selftest-settings` exit 0 (config written to the temp path, mode 0600, deterministic defaults); `--selftest-load` exit 0 (values read back). The designed legacy-config fallback was also observed live: with the temp config absent, `initialize` loaded the maintainer's real legacy `~/.config/filen-drop/config.json` read-only (both real config files' mtimes predate the test runs, so nothing real was modified). Both suites re-run after the change: Rust 30/30 and Python 35/35 passing. Still unrun: visual check on a real Plasma display, real uploads through the Rust UI, and Rust packaging.
- Release preparation (2026-12-27): Plasma theme integration ported to the Rust app — `rust/gui/src/main.rs` defaults `QT_QPA_PLATFORMTHEME=kde` under Plasma and adds `/usr/lib/qt6/plugins` (platform themes) and `/usr/lib/qt6/qml` (style modules) through the Qt API when the KDE plugin exists. `build-rust-appimage.sh` created with manual Qt bundling (linuxdeployqt refuses glibc>2.35 hosts; the script prints the bundle's glibc floor). Executed: Rust tests 30/30, release build (1m28s), AppImage built at `dist/ShareDrop-rust-x86_64.AppImage` (47,348,216 bytes, SHA-256 `9afc74452de2f69d29176ca82352159a2dfd2698a7b30ce7ea6ed2e2d08619f8`), archive-verified, offscreen boot exit 124 with empty log, `--selftest-validation` through the AppImage exit 0, and `QT_DEBUG_PLUGINS=1` shows bundled Qt plugins loading from the AppImage mount while the system `KDEPlasmaPlatformTheme6.so` is found via `/usr/lib/qt6/plugins`. **Bundle glibc floor: GLIBC_2.44** (Arch's libQt6Qml/libQt6Gui; the binary alone needs 2.39) — the AppImage requires glibc 2.44+; wider compatibility needs a CI build on an older-glibc image with newer Qt (hardening item, not done). Authored but **not executed**: `packaging/rust/PKGBUILD`, `packaging/rust/deb/control` + `build-deb.sh`, `packaging/rust/sharedrop.spec` + `build-rpm.sh`, `packaging/rust/sharedrop.flatpak.yml`, and the CI workflows `.github/workflows/build.yml` + `release.yml`. `docs/PACKAGING.md` created; `README.md` and `AGENTS.md` updated for the Rust-primary app and the release process.
- Release v1.0.0 (2026-12-27): versions bumped to 1.0.0 in `rust/gui/Cargo.toml` and `rust/core/Cargo.toml` (the Python app remains at 0.4.0 as the legacy line). The maintainer performed the real upload test through the Rust GUI and confirmed it works ("works great"), then authorized the full release. The AppImage was rebuilt with the 1.0.0 version string and re-verified (offscreen boot + self-test) before tagging.
- Rust GUI revision after maintainer feedback (2026-12-27): the Share tab is again a drag-and-drop target (QML DropArea over the whole tab, first dropped URL only — one file at a time — with a highlight overlay and hint text); the Settings tab separates providers into themed GroupBox sections (Filen.io, Proton Drive) so future providers can be added as new groups; the image category label changed from "Photo" to "Image" in both the Rust and Python apps (display labels only — category ids and remote folder paths such as /Sharing/Photos are unchanged for config compatibility), with README.md, docs/PROVIDERS.md, and this file updated to match; layout scaling fixed (StackLayout pages fill the window, ScrollView content uses availableWidth so fields and bars track the window width, minimum window size set); and the application window icon is set from the embedded qrc resource (packaging/sharedrop.svg via rust/gui/resources.qrc) through a small C++ helper (rust/gui/include/iconhelper.h), because Qt 6 ApplicationWindow has no icon property and cxx-qt-lib has no QIcon wrapper — QIcon resource paths use the :/ prefix, not qrc:/. Re-verified: `cargo build` exit 0 with no warnings; offscreen boot exit 124 with an empty log; all four self-tests exit 0; Rust 30/30 and Python 35/35 passing. Interactive drag-and-drop and the visual check on a real display remain unrun (maintainer testing).
- Rust GUI revision 2 after maintainer feedback (2026-12-27): file-type detection is automatic with a manual override, mirroring the Python app — the category combo offers "Automatic (detect)" plus Image/Video/Other; the controller stores `detected_category` (updated on every file selection via `detect_file_category`) and `category_auto`, and `startUpload` uses the detected category in automatic mode or the manual override otherwise; a hint label shows "Detected type: X." or "Detected type: X; manual type: Y."; the destination preview follows the effective category. Default window height reduced from 760 to 640 to remove wasted space on the Share tab. Re-verified: `cargo build` exit 0 with no warnings; offscreen boot exit 124 with an empty log; all four self-tests exit 0 (validation/worker selftests now set `category_auto = false` to exercise the manual-override path); Rust 30/30 and Python 35/35 passing.
- Known packaging wart: appimagetool warned that the AppDir `.DirIcon` is an SVG symlink. It created the AppImage anyway but stated that a future release will refuse an invalid `.DirIcon` (it expects a PNG). The icon may not render in some file managers; convert it to PNG before the next build.

These results establish Python syntax, the automated suite (including from a clean checkout), AppImage archive integrity, an offscreen boot, and one real Filen.io success path on the maintainer's desktop. They do not establish the full manual matrix, Plasma integration details, or real Proton Drive behavior.

## Not executed for this revision

The following remain unrun:

- Large-font layout, native drag-and-drop, clipboard, and desktop-association checks, plus visual confirmation of the Plasma theme fix on a real display (theme plugin loading is verified headlessly; see the evidence section).
- Real MIME detection across photos, camera/raw images, videos, documents, and ambiguous extensions.
- Real Proton Drive authentication, uploads, public links, conflict handling, expiration, and existing-link settings.
- Filen.io failure paths, same-name conflict behavior, expiration options, and the viewer-download toggle (only the success path was exercised).
- CI.
- Rust GUI: visual check on a real Plasma display, interactive drag-and-drop, real uploads through the Rust UI, and Rust packaging (AppImage). Headless self-tests cover the validation path, the worker thread with a harmless `/bin/true` CLI, and the config save/load roundtrip (see the milestone 3 bullets); interactive and real-provider behavior remain unrun.
- CI workflows (`.github/workflows/build.yml`, `release.yml`) and the deb/rpm/flatpak/Arch packaging files are authored but have never been executed; the AppImage build script has been executed once locally (see the release-preparation bullet).
- CI history (2026-12-27): `build.yml` is green after one fix (the python job needed libEGL/libgl/libxkbcommon/libdbus/libfontconfig on the bare runner; the rust job passed first try, including all four GUI self-tests on a clean Arch container). `release.yml` rounds: R1 all jobs failed (rsvg-convert→librsvg package name, updpkgsums/makepkg-as-root, trixie rustc too old, rpm relative path + changelog weekday, flatpak system remote); R2 appimage+rpm succeeded, arch failed on private-repo tarball 404, flatpak/deb dropped per maintainer decision; R3 arch exit 127 (no git in container); R4 arch exit 128 (checkout before git install — reordered); R5 arch 'dubious ownership' (added safe.directory); R6 makepkg LTO link failure (makepkg injects Arch CFLAGS/LDFLAGS — PKGBUILD now builds with a clean flag env + !lto); R7 package BUILT but runner event.json access denied (chown -R /__w narrowed to packaging/rust, !debug added); R8 **all three jobs (appimage, arch, rpm) succeeded**, publish failed on missing git context (checkout added). The R8 artifacts were downloaded and verified locally — CI AppImage boots clean (exit 124, empty log) and passes --selftest-validation; arch pkg contains usr/bin/sharedrop + desktop + icon with correct .PKGINFO (1.0.0-1, x86_64); rpm is a valid fc45 package with binary + desktop + icon + LICENSE — and **attached to release v1.0.0** (AppImage 40,671,736 bytes, arch pkg 1,279,158 bytes, rpm 1,096,173 bytes). A final dispatch validates the fixed publish job end-to-end for future tag releases. **Final validation run (52086721727) completed fully green: arch, rpm, appimage AND publish all succeeded** — the complete future-release path (tag push → native-distro package builds → automatic attach to the GitHub release) is proven. Release v1.0.0 assets after the final run: ShareDrop-rust-x86_64.AppImage (40,671,736 B), sharedrop-1.0.0-1-x86_64.pkg.tar.zst, sharedrop-1.0.0-1.fc45.x86_64.rpm.

An AppImage was generated and archive-verified in this session (see above) and has since been used on the maintainer's desktop for a real Filen.io upload and link. The preparation-handoff source ZIP was checked for structure and embedded file bytes only. A local Git repository was initialized, reconciled with the remote, and the `v0.4.0` pre-release was published on `ThriV13/sharedrop` in this session; no CI workflow exists.

## Build invocation

Use this command on an authorized Linux machine with network access:

```bash
bash build-appimage.sh
```

Invoking through `bash` does not depend on an executable bit surviving a source copy. The script installs `AppRun` with mode `0755` inside the AppDir; this was executed successfully on 2026-12-26 (see the evidence section).

The build installs dependencies, runs compilation and tests, builds with PyInstaller, assembles the AppImage, and performs archive checks before replacing the architecture-specific output. An archive check alone does not prove GUI or provider behavior.

## Required clean-checkout checks

From the repository root, with the runtime dependencies installed:

```bash
python -m compileall -q src tests run_sharedrop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python -m unittest discover -s tests -v
```

These checks were run on the maintainer's machine and again from a fresh clone of `origin/main` (results above). Re-run them from a clean checkout before any future release. Record the actual commands and results. If a check cannot run, leave it explicitly listed as unrun.

## Required manual matrix

### Desktop

- Source and packaged AppImage launch.
- Plasma colors, icons, widget style, spacing, and general system font, including a large-font session.
- One-file drag-and-drop and file browsing.
- Image, Video, Other, ambiguous formats, and manual category override.
- Copy link, Open link, Copy log, and Clear log.
- Desktop file association where supported.

### Configuration

- Independent Filen and Proton CLI paths and category folders.
- Provider selection persistence after restart.
- Legacy Filen `folder` migration, including a custom video destination.
- Shared expiry and Filen-only download-preference behavior.
- Confirmation that local configuration and credentials are not tracked by Git.

### Filen.io

- Full destination preview and same-name replacement warning.
- Image, Video, and Other uploads with non-sensitive files.
- Remote-name editing without local rename.
- Expiration and viewer-download options.
- Public-link creation, URL extraction, Copy link, and Open link.
- Failed upload with no subsequent public-link command.

### Proton Drive

- `/my-files/Sharing/...` destinations and existing parent folders.
- Rejection of unsupported roots and unsafe names.
- Temporary hard-link/copy behavior for edited names, including cleanup after success and failure.
- Differing same-name revisions and identical-content skips.
- Relative expiry conversion and the behavior of `never`.
- Viewer links and the absence of a promised download restriction.
- Existing link password and expiration settings before reusing a filename.
- Validated `urlAccess.url` extraction without publishing full sharing JSON.
- Failed upload with no subsequent public-link command.

## Release rule

Do not tag or publish a release until the clean-checkout checks, relevant manual matrix, license decision, security review, and packaged-app test are complete. Update this file with evidence rather than assumed results.

Exception recorded 2026-12-26: the maintainer explicitly authorized the `v0.4.0` **pre-release** while the unrun items above remain open; the release notes list them, and the pre-release label marks the draft status.

Exception recorded 2026-12-27: the maintainer performed the real upload test through the Rust GUI and confirmed it works ("works great"), then explicitly authorized the `v1.0.0` **full release** of the Rust app with the AppImage, Arch, deb, rpm, and flatpak formats. Remaining unrun items (real Proton Drive operations, Filen failure paths, large-font layout, CI-built packages) are listed in the release notes.

Housekeeping recorded 2026-12-27: at the maintainer's request, the `v0.4.0` pre-release was deleted from GitHub releases (the `v0.4.0` git tag was later deleted too — see the public-release preparation section below), and the personal name was removed from the README license line (now "Copyright (C) 2026 ShareDrop contributors"). The v1.0.0 release shipped AppImage, Arch, and rpm assets only; flatpak and deb were dropped by maintainer decision before publishing.

## UI redesign recorded 2026-12-27 (maintainer mockup)

Share tab redesigned per the maintainer's mockup: large drag-and-drop zone with a theme-colored upload glyph (QML Canvas, `palette.text`) next to a right column holding the provider, file-category, link-expiry selectors and the Filen download checkbox; path field + Browse below; remote-name field with placeholder; same-name replacement warning (Filen) / conflict note (Proton); full-width Upload & Share button. Fields use tooltips + placeholders instead of visible labels; combos always show a current value. Link expiry shows friendly values ("7 days"), defaults to 7 days, and the last used value is remembered: new `savePreferences` invokable (controller.rs) persists provider/expiry/downloadable immediately on change, quietly. Settings tab: per-provider GroupBoxes kept, fields now use placeholders + tooltips instead of stacked labels. Window default 880x620, minimum 660x520. All product invariants preserved (confirmation dialog, remote-only rename, detected+manual type shown, Copy/Open link, whole-tab drop taking the first URL).

Evidence (maintainer machine, 2026-12-27):
- `cargo build -p sharedrop-gui` (debug): OK. One fixed during bring-up: `hoverEnabled` on a `Label` (Label is not a Control) — drop-zone tooltip moved to the zone Rectangle via a hover-only MouseArea.
- Offscreen boot (`QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1`, temp config): exit 124 after 25 s, empty log — QML loads cleanly.
- GUI self-tests: `--selftest-validation` exit 0 ("Not a readable file"), `--selftest-worker` exit 0 ("did not return a public URL", no link command after failed upload), `--selftest-settings` exit 0 ("Settings saved."), `--selftest-load` exit 0 (provider/cli round-trip).
- `cargo test -p sharedrop-core`: 30/30 (15 core + 7 proton + 8 config). Python suite: 35/35.
- `savePreferences` verified present in the binary meta-object (strings count 5).
- `makepkg -sf` in packaging/rust (source tarball from `git archive HEAD`): exit 0, produced `sharedrop-1.0.0-2-x86_64.pkg.tar.zst` (1,217,204 B, pkgrel bumped to 2 for the test build). Packaged binary verified to contain the new code (`savePreferences` present in meta-object strings) and passes offscreen boot (exit 124, empty log) plus `--selftest-validation` (exit 0).
- NOT yet verified: real-display look on Plasma (maintainer tests via the Arch package), tooltips/hover behavior live, large-font layout.

## Tray icon, notifications, autostart recorded 2026-12-27

Added: system tray icon (Qt.labs.platform SystemTrayIcon) with normal blue icon when idle and orange `packaging/sharedrop-active.svg` while an upload runs; left-click opens the window, right-click menu (Open/Quit); closing the window hides to the tray when a tray is available (else quits). Upload completion shows a notification; clicking it copies the share link to the clipboard via the new `copyToClipboard` invokable (C++ helper `sharedrop_copy_to_clipboard`) instead of opening the app; failures notify too. Settings checkbox "Start ShareDrop with the system in the background" writes/removes `~/.config/autostart/sharedrop.desktop` (new Qt-free core module `autostart.rs`, `SHAREDROP_AUTOSTART_DIR` env override) launching with `--background` (window hidden unless no tray is available).

Architecture note: the app now constructs a **QApplication** (QtWidgets) via `sharedrop_create_application` in iconhelper.h — a plain QGuiApplication aborts ("Cannot create a QWidget without QApplication") when the tray context menu (QMenu) is created. `build.rs` links Qt6Widgets; the AppImage script bundles it automatically via `ldd`; PKGBUILD depends covers it via qt6-base. Notification watching uses bound QML properties (`watchedResultUrl`/`watchedStatus`) because cxx-qt notify signals keep snake_case names.

Evidence (maintainer machine, 2026-12-27):
- `cargo build -p sharedrop-gui` (debug): OK (bridge + Qt6Widgets link).
- Offscreen boot: exit 124 after 25 s; log only benign offscreen-platform notes ("does not support raise()", "grabbing the keyboard") — no QML errors, no QWidget abort. `ldd` confirms libQt6Widgets.so.6 linked.
- `--background` offscreen boot: exit 124 (no-tray fallback keeps the window visible).
- GUI self-tests: `--selftest-validation`/`--selftest-worker`/`--selftest-settings`/`--selftest-load` all exit 0; new `--selftest-autostart` (with SHAREDROP_AUTOSTART_DIR=/tmp/sd-autostart) exit 0 — enable/disable round trip through the real invokable, temp dir left empty.
- `cargo test -p sharedrop-core`: 35/35 (15 core + 7 proton + 8 config + 5 new autostart). Python suite: 35/35.
- Tray icon SVGs render correctly (blue idle / orange active verified visually at 128px).
- NOT yet verified on a real display: tray icon presence/behavior on Plasma, orange state during a real upload, notification appearance and click-to-copy, hide-on-close, autostart at login — maintainer verifies via the Arch package.

## Tray click-to-copy + larger upload button recorded 2026-12-27

Upload & Share button enlarged (preferredHeight 60, bold). After a successful upload the FIRST tray icon click copies the link to the clipboard (new `linkPendingCopy` state, armed when result_url becomes non-empty, consumed by any copy action — notification or tray click — and disarmed when a new upload clears the link); subsequent tray clicks open the window. Tray tooltip reflects the state ("click to copy the link"). Close-to-tray on window close was already in place from the previous change (hides when a tray is available, quits otherwise).

Evidence: debug build OK; offscreen boot exit 124 with no QML errors; all 6 GUI self-tests exit 0, including new `--selftest-trayclick` ("copied: true opened: true" — first click copies and keeps the window hidden, second click opens it). Core 35/35 and Python 35/35 unchanged (no core/Python changes in this round; suites re-run for the GUI change earlier). Real-display behavior (tooltip, click flow on Plasma) remains maintainer-verified via the Arch package.

## Single-instance guard recorded 2026-12-27

Launching the app while it is already running (including hidden in the tray) now forwards a "show window" request to the running instance and exits, instead of starting a second process. Implementation: `sharedrop_ensure_single_instance` in iconhelper.h — first process holds a QLockFile (runtime dir, per-UID name) and listens on a per-UID QLocalServer socket; later launches connect (with brief retry covering the primary's startup window), send "show", and exit 0. The primary shows/raises/activates all windows on connection and logs "ShareDrop: show request from another instance". build.rs now also links Qt6Network (AppImage bundles it via ldd; PKGBUILD covered by qt6-base).

Evidence (maintainer machine, 2026-12-27): two-process offscreen test — instance A kept running; instances B and C each exited 0 immediately (not the 124 timeout) with empty logs; A's log showed both "show request" lines plus the raise/activate calls. Fresh start after killing A: exit 124, runs normally (stale lock/socket recovered). All 6 GUI self-tests still exit 0 with the guard active (sequential runs release the lock on exit). Real-display behavior (taskbar relaunch focusing the existing window) remains maintainer-verified via the Arch package.

## Green "ready to copy" tray state recorded 2026-12-27

Tray icon now has three color states: blue idle, orange while uploading, green (`packaging/sharedrop-success.svg`) when an upload has finished and the link is ready to copy (`linkPendingCopy` armed). Copying via tray click or notification returns the icon to blue; a new upload re-arms green. The `--selftest-trayclick` self-test now asserts all three icon states by reading back `trayIcon.icon.source`.

Also added `SHAREDROP_INSTANCE_SUFFIX` env override to the single-instance guard (same test-isolation pattern as SHAREDROP_CONFIG / SHAREDROP_AUTOSTART_DIR): the lock/socket are per-UID, so headless test runs must set this to avoid colliding with the maintainer's running desktop instance (without it, test processes forward "show" to the desktop instance and exit 0, which looks like a boot failure). All headless runs in this session after this change use SHAREDROP_INSTANCE_SUFFIX=agent-test.

Evidence: debug build OK, zero warnings; offscreen boot exit 124 with no errors (with the suffix set); `--selftest-trayclick` exit 0 with "orange: true green: true copied: true opened: true"; all 6 GUI self-tests exit 0 with the suffix set; the three icon SVGs verified visually side by side. Real-display green state remains maintainer-verified via the Arch package.

## Direct in-app upload + context-menu integration recorded 2026-12-27

Maintainer request: the Upload & Share button now uploads directly (no confirmation dialog in-app; the tab shows file/destination/expiry for review). External launches WITH a file argument keep the confirmation dialog: Dolphin context menu via new KIO servicemenu `packaging/sharedrop-servicemenu.desktop` (Share submenu -> "Upload with ShareDrop", single-file selection, installed by PKGBUILD to /usr/share/kio/servicemenus and by the rpm spec; build-rpm.sh copies it into SOURCES), and Open With (desktop entry already passes %f). File arguments reach the app two ways: fresh launch (new `startup_file` property, parsed in the C++ helper from QCoreApplication::arguments, first non---flag arg) and forwarded from a later instance over the single-instance socket (message now carries the path; primary stores it, QML polls `takePendingFile` every 400 ms). Both paths call `handleExternalFile`: setSourcePath (new invokable sharing logic with set_source_url) + show window + confirmation dialog. In-app button no longer opens the dialog.

Evidence (maintainer machine, 2026-12-27, all with SHAREDROP_INSTANCE_SUFFIX=agent-test): debug build OK; offscreen boot exit 124, no errors; all 7 GUI self-tests exit 0 including new `--selftest-external` ("ok: true name: sharedrop-selftest-file.txt dialog: true"); fresh launch with a file argument: exit 124 with "EXTERNAL-FILE: /tmp/sharedrop-selftest-file.txt" in the log; two-process test: second instance launched WITH a file exited 0 and the primary logged both the show request and "EXTERNAL-FILE: <path>" (forwarded through the socket, picked up by the polling timer). Real-display Dolphin menu appearance and the confirmation flow remain maintainer-verified via the Arch package.

Note (same day, pkgrel 8): the KIO servicemenu above was REPLACED by a native KDE Purpose plugin (next section) at the maintainer's request — he wants ShareDrop in Dolphin's existing "Share" submenu, and a servicemenu cannot merge into it (different mechanism).

## KDE Purpose plugin (Dolphin Share submenu) recorded 2026-12-27

Maintainer request: his Dolphin already has a "Share" submenu (KDE Purpose framework: email, Bluetooth, KDE Connect, clipboard, Imgur, Nextcloud). The KIO servicemenu from pkgrel 7 created a SEPARATE "Share" submenu; he wants ShareDrop inside the existing one. A servicemenu cannot merge into Purpose's submenu (different mechanism), so the servicemenu was removed and replaced by a native KF6 Purpose plugin in `packaging/purpose/`:

- `sharedropplugin.json` — KPlugin metadata (Name ShareDrop, Icon sharedrop, GPL-3.0-only) + `X-Purpose-ActionDisplay` "Upload with ShareDrop" (Polish: "Prześlij przez ShareDrop"), `X-Purpose-PluginTypes: ["Export"]` (same as the Imgur plugin, which visibly appears in his menu), `X-Purpose-Constraints: []` (matches all files, same as the clipboard plugin), `X-Purpose-Configuration: []`.
- `sharedropplugin.cpp` — `ShareDropJob : Purpose::Job` reads `data()["urls"]`, takes the first local file, launches `QProcess::startDetached("sharedrop", {path})` (fallback `/usr/bin/sharedrop`), then `emitResult()`. The launched app's existing startup-file flow shows the window + confirmation dialog. `ShareDropPlugin : Purpose::PluginBase` with `createJob()`; `K_PLUGIN_FACTORY_WITH_JSON` embeds the JSON at compile time.
- `CMakeLists.txt` — per-framework `find_package(KF6Purpose)` / `find_package(KF6CoreAddons)` (no ECM module path needed), target `PREFIX ""` (upstream plugins have no lib prefix), installs to `${CMAKE_INSTALL_LIBDIR}/qt6/plugins/kf6/purpose`.
- `plugintest.cpp` — headless test that mirrors Purpose's own loading code (upstream `src/configuration.cpp`): `KPluginMetaData` + `KPluginFactory::instantiatePlugin<QObject>()` + `dynamic_cast<Purpose::PluginBase*>`, then runs the job with one file URL.

Packaging: PKGBUILD pkgrel 8 builds the plugin in `build()` (cmake) and installs it via `DESTDIR="$pkgdir" cmake --install` in `package()`; `purpose` added to depends+makedepends, `kcoreaddons` to makedepends. rpm: build-rpm.sh compiles the plugin on Fedora (cmake) and passes it to the spec as `%{plugin}`; spec installs to `%{_libdir}/qt6/plugins/kf6/purpose/` and requires `kf6-purpose`. CI release.yml: arch job installs `purpose kcoreaddons`, rpm job installs `kf6-purpose-devel kf6-kcoreaddons-devel`. `packaging/sharedrop-servicemenu.desktop` deleted. AppImage cannot ship the plugin (Dolphin loads Purpose plugins from system dirs only) — documented in README.

Evidence (maintainer machine, 2026-12-27): plugin + test built clean with cmake (Release); `sharedropplugintest` exit 0 with output "metaData valid: true name: ShareDrop id: sharedropplugin", "ActionDisplay: Upload with ShareDrop / Prześlij przez ShareDrop", "PluginTypes: [Export] Constraints: []", "plugin instance OK: ShareDropPlugin", all steps through clean deletes, "PLUGIN-TEST done"; the job's `startDetached` launched the dev binary (PATH overridden to a `sharedrop` symlink — never the installed /usr/bin/sharedrop) which logged "EXTERNAL-FILE: /tmp/sharedrop-selftest-file.txt", proving the full plugin -> app -> confirmation-dialog chain headlessly (SHAREDROP_INSTANCE_SUFFIX=agent-test, QT_QPA_PLATFORM=offscreen). Two harness bugs found and fixed during testing: (1) `factory->create<Purpose::PluginBase>()` returns null — Purpose actually uses `instantiatePlugin<QObject>` + dynamic_cast (create<T> looks up by class name); (2) KJob autoDelete defaults to true so the job self-deletes on emitResult — the test must call `setAutoDelete(false)` before manual delete (was a double-free segfault, exit 139). One test run without env overrides briefly launched the installed app on the real display (PID 176477, killed immediately; no other instance was running); all later runs use the full override set. Real-display menu appearance in Dolphin's Share submenu remains maintainer-verified via the Arch package (pkgrel 8).

Package evidence (pkgrel 8, same day): `makepkg -sf` exit 0 built `packaging/rust/sharedrop-1.0.0-8-x86_64.pkg.tar.zst` (1,240,528 B). Package contents verified by `tar -tf`: `usr/bin/sharedrop`, `usr/lib/qt6/plugins/kf6/purpose/sharedropplugin.so`, desktop entry, icon, LICENSE — and ZERO servicemenu files. Extracted package re-tested headlessly: `sharedropplugintest` against the PACKAGED `sharedropplugin.so` exit 0 ("metaData valid: true name: ShareDrop", "plugin instance OK: ShareDropPlugin", "PLUGIN-TEST done") and the job launched the PACKAGED binary (PATH symlink), which logged "EXTERNAL-FILE: /tmp/sharedrop-selftest-file.txt"; packaged binary offscreen boot exit 124 with no errors. The makepkg "$srcdir reference" warning on usr/bin/sharedrop is pre-existing (Rust binary embedded paths, present since earlier pkgrels). rpm/AppImage CI paths for the plugin are UNRUN locally (Fedora-only build) — they run in release.yml CI at tag time.

## Popup-only confirmation for context-menu shares recorded 2026-12-27

Maintainer request: when sharing from the Dolphin context menu, only the confirmation popup should appear — not the entire application window. Changes:

- The in-window `Dialog` was replaced by a standalone top-level `Window` (`confirmWindow` in main.qml, `import QtQuick.Window` added for `Window`/`Screen`): fixed 480 wide, content-height, centered on screen, `Qt.Dialog` flag, application-modal, `transientParent` follows the main window only when it is visible, Plasma theme colors (`root.palette.window`), Cancel/Upload buttons, window X = cancel.
- `handleExternalFile(path, freshLaunch)` no longer calls `showWindow()`; it loads the file and shows only the popup. New `confirmExternalUpload()` (hide popup, upload in background — tray/notifications track the result) and `cancelExternalUpload()` (hide popup; quits only when `externalFreshLaunch` — a process started solely for the file — otherwise the running app keeps going).
- Initial visibility: `visible: (!startBackground && !startWithFile) || !trayIcon.available` — file launches start with the main window hidden (no-tray fallback kept so the app stays reachable). `startWithFile` is a QML-side mirror of the C++ `sharedrop_startup_file()` rule (first non-`--` argument) because `controller.startup_file` is set in `initialize()`, after the binding first evaluates.
- Single-instance guard (iconhelper.h): a connection carrying a file path now logs "ShareDrop: file forward from another instance" and does NOT show/raise any window (previously all windows were raised on every connection, which would have popped the main window). Plain "show" requests still raise all windows.
- Self-tests: `--selftest-external` rewritten (asserts file loaded + popup visible + main window NOT visible); new `--selftest-external-quit` (fresh-launch cancel must exit 0 via Qt.quit; a missing quit would hit the timeout) and `--selftest-external-noquit` (forwarded cancel must leave the process alive; caller kills it).

Evidence (maintainer machine, 2026-12-27, all headless with SHAREDROP_INSTANCE_SUFFIX=agent-test, QT_QPA_PLATFORM=offscreen): debug build OK (9 s; two pre-existing unused_mut warnings in controller.rs, untouched by this change); all 7 existing GUI self-tests exit 0, including "SELFTEST-EXTERNAL ok: true name: sharedrop-selftest-file.txt popup: true mainWindow: false"; `--selftest-external-quit` exit 0 with "SELFTEST-EXTERNAL-QUIT popup: true mainWindow: false" (fresh cancel quits); `--selftest-external-noquit` process still alive 4 s after the cancel timer (forwarded cancel does not quit; killed by the caller); fresh launch with a file argument stays alive showing the popup and logs "EXTERNAL-FILE: /tmp/sharedrop-selftest-file.txt"; two-process test: secondary with a file exits 0 and the primary logs "ShareDrop: file forward from another instance" + "EXTERNAL-FILE: <path>" (no window raise), then a plain secondary exits 0 and the primary logs "ShareDrop: show request from another instance" (normal relaunch still raises the window); `cargo test --workspace` exit 0 (35 tests: 15 core + 7 proton + 8 config + 5 autostart). Real-desktop appearance of the popup (centering, Plasma theme, modality) remains maintainer-verified via the Arch package (pkgrel 9).

Package evidence (pkgrel 9, same day): `makepkg -sf` exit 0 built `packaging/rust/sharedrop-1.0.0-9-x86_64.pkg.tar.zst` (1,250,362 B); contents verified (binary, Purpose plugin, desktop entry, icon, LICENSE). Extracted packaged binary re-tested headlessly: `--selftest-external` exit 0 ("ok: true ... popup: true mainWindow: false"), `--selftest-external-quit` exit 0, fresh launch with a file argument stays alive logging "EXTERNAL-FILE: /tmp/sharedrop-selftest-file.txt".

## Release v1.1.0 recorded 2026-12-27

Version bump: rust/gui/Cargo.toml + rust/core/Cargo.toml 1.0.0 -> 1.1.0; PKGBUILD pkgver=1.1.0 pkgrel=1 (the pkgrel 9 build of 1.0.0 is code-identical to this release). Release contents vs v1.0.0: UI redesign per maintainer mockup, tray icon with three color states + notifications + autostart, single-instance guard with file forwarding, green ready-to-copy tray state, direct in-app upload, KDE Purpose plugin for Dolphin's existing Share submenu (replaces the pkgrel-7 KIO servicemenu), popup-only confirmation for context-menu shares.

Maintainer real-upload test (release rule): confirmed by the maintainer on 2026-12-27, during release approval, that a real upload (actual file to Filen.io or Proton Drive) with the pkgrel 9 build — the build whose code ships as v1.1.0 — completed successfully, including the context-menu popup flow ("works perfectly").

Release gate evidence (2026-12-27, all headless with SHAREDROP_INSTANCE_SUFFIX=agent-test): `cargo test --workspace` exit 0 (35 tests); legacy Python suite `python -m unittest discover -s tests` 35/35 OK; all 9 GUI self-tests pass (validation, worker, settings, load, trayclick, external, autostart exit 0; external-quit exit 0; external-noquit process alive after cancel); `build-rust-appimage.sh` exit 0 (includes core tests + release build + archive verification, sha256 a120031654f7ac056a9a8d53b641a99ecad4294da0537de0c447d82e364b5314) producing `dist/ShareDrop-rust-x86_64.AppImage` (50,727,416 B); AppImage offscreen boot exit 124 with no errors and AppImage `--selftest-external` exit 0 ("ok: true ... popup: true mainWindow: false"). Arch package for 1.1.0 is built by CI on the tag (same PKGBUILD path verified locally through pkgrel 9); rpm built by CI on Fedora (UNRUN locally — Fedora-only toolchain).

## Public-release preparation recorded 2026-12-27

Pre-public audit (working tree + full history): no tokens/keys/passwords, no personal emails (only GitHub noreply addresses and the AI co-author trailers), no real share links (only abc123 test fixtures), no personal file paths, no untracked files at risk, all build artifacts gitignored. Found: the maintainer's real name in every commit's author/committer fields, in three packaging files (PKGBUILD, deb/control, rpm spec changelog), and in historical README copyright blobs including the v0.4.0 tag tree.

Maintainer decisions: scrub the name everywhere, rewrite history to a neutral author, delete the v0.4.0 tag, agent flips repo visibility via gh. Execution: history rewritten with git filter-repo — a mailmap maps the old author/committer identity to "ThriV13 <95149964+ThriV13@users.noreply.github.com>" and replace-text removes the real name from all blobs (replaced with "ShareDrop contributors"). Verified after rewrite: zero name remnants in any diff or blob at any ref, 39 commits preserved, authors neutral, Python suite still 35/35. All commit hashes changed; remote releases and tags were deleted and re-published by CI on the fresh tag pushes; the v0.4.0 tag was deleted locally and remotely. A pre-rewrite backup bundle stays on the maintainer's machine only (never published). README gained the AI disclaimer: the app was made almost entirely by AI to fulfill the maintainer's own fast/easy sharing need, it is only a GUI for the existing Filen/Proton CLI tools, and everything made this way should remain free and open source (GPL v3); AGENTS.md protects that section.

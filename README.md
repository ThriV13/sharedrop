# ShareDrop

ShareDrop is a small Qt 6 desktop app for uploading one local file and creating a public link. It supports **Filen.io** and **Proton Drive**, with **Share**, **Settings**, and **Activity** tabs; the provider selector sits on the Share tab.

## Disclaimer: made almost entirely by AI

This app was made basically entirely by AI — designed, written, and debugged through conversations with an AI coding agent, at the maintainer's direction. It was built to fulfill one personal need: fast and easy uploading of files to share with friends. It is nothing more than a GUI for existing, fantastic tools that were already present — the Filen.io and Proton Drive command-line clients do all the real work; ShareDrop only wraps them in a convenient desktop interface.

Everything made like this — entirely by AI — should remain free and open source. ShareDrop is licensed under the GNU GPL v3 and is intended to stay free and open source.

The primary implementation is the **Rust app** (`rust/`, cxx-qt + QML/QtQuick); the **Python app** (`src/`, PySide6) remains as the reference implementation and legacy 0.4.0 line. Both share the same behavior, configuration format, and provider contracts.

The configuration location moved to `~/.config/sharedrop/config.json`, with automatic fallback to the legacy `~/.config/filen-drop/config.json`. This is an unofficial third-party frontend; it does not bundle either CLI and does not use Proton branding.

> **Status:** v1.1.0 is released (AppImage, Arch package, Fedora rpm). The Rust app passes its automated suites (35 Rust tests, 35 Python tests, 9 headless GUI self-tests), the AppImage builds and boots cleanly, and real uploads through the Rust GUI are maintainer-confirmed. See [VERIFICATION.md](VERIFICATION.md) for the full evidence record.

## Project documentation

- [Development and architecture](docs/DEVELOPMENT.md)
- [Provider contracts](docs/PROVIDERS.md)
- [Packaging and releases](docs/PACKAGING.md)
- [Coding-agent instructions](AGENTS.md)
- [Contributing](CONTRIBUTING.md)
- [Security and privacy](SECURITY.md)
- [GitHub and agentic-workflow setup](GITHUB_SETUP.md)

## Workflow

1. Choose **Filen.io** or **Proton Drive** in the **Storage provider** selector.
2. Drop one file onto **Share**, or use **Browse…**. Images, videos, audio, documents, archives, and unknown files can be selected.
3. Review the detected type and destination. Use **File type** to choose **Automatic (detect)**, **Image**, **Video**, or **Other** manually.
4. Edit the **public file name** if needed. This changes only the remote name, not the local file.
5. Click **Upload & Share…** and confirm the public-sharing dialog.
6. After a successful upload and link operation, use **Copy link** or **Open link**. Activity records the operation.

Nothing is uploaded before confirmation. Only one file is accepted at a time. A failed upload stops the job before the public-link command.

## Provider-specific behavior

### Filen.io

The existing Filen command flow is preserved and uses argument arrays without a shell:

```text
filen --no-input upload --resume <source> <remote>
filen --no-input public-link <remote> --expires <value> --no-password <--download|--no-download>
```

Default category destinations are:

- **Image**: `/Sharing/Photos`
- **Video**: `/Sharing/Clips`
- **Other**: `/Sharing/Files`

The three destinations are editable as full remote paths. The previous `folder` setting remains the video destination for compatibility, and is saved alongside `video_folder`. A legacy custom video folder outside `/Sharing` is retained until edited.

A same-name remote file may be replaced by the Filen CLI; the confirmation dialog warns about this. Create missing remote parent folders first if the installed Filen CLI does not create them automatically.

### Proton Drive

The app targets the documented Proton Drive CLI interface. The official reference checked on 2026-12-26 describes Drive CLI v0.9.0; check the installed CLI's help if using another version.

Upload and link commands are constructed as argument arrays without a shell:

```text
proton-drive filesystem upload --json --skip-thumbnails \
  --folder-conflict-strategy merge \
  --file-conflict-strategy create-new-revision \
  <source> <parent-folder>

proton-drive sharing set-url --json --role viewer \
  [--expiration <ISO-8601-UTC-timestamp>] <remote-file>
```

Proton uploads into a **parent folder** and takes the remote basename from the local source. If the edited public name differs from the source basename, ShareDrop creates a temporary hard link, or a `shutil.copy2` fallback, with the requested name. The temporary item is removed afterward; the original local file is not renamed.

Default Proton destinations are:

- **Image**: `/my-files/Sharing/Photos`
- **Video**: `/my-files/Sharing/Clips`
- **Other**: `/my-files/Sharing/Files`

Proton destinations must be under `/my-files`, `/devices`, or `/shared-with-me`. Parent folders must already exist; the app does not invent or run a folder-creation command. The official CLI provides `filesystem create-folder` for preparing them separately.

`--file-conflict-strategy create-new-revision` creates a new revision for a differing same-name file. Proton automatically skips a file with the same name and content. The app still proceeds to create or update the public link after a successful CLI exit.

Relative expiry choices are converted to ISO 8601 UTC timestamps. **never** omits `--expiration`. Proton creates a viewer link; it has no documented equivalent to Filen's `--no-download` option. Therefore the download checkbox is Filen-only, its Filen value is preserved, and Proton jobs do not claim to restrict downloads.

The app does not supply a Proton link password. It also does not verify how the CLI preserves or changes password and expiration settings on an already-existing public link. Check those settings in Proton Drive before sharing, especially when reusing a remote filename.

## Settings and CLI discovery

Settings are stored in:

```text
~/.config/sharedrop/config.json
```

They are saved when changed and when the window closes. The selected provider is stored as `provider` (`filen` or `proton`). Filen and Proton have independent CLI paths and category folders:

- Filen: `cli`, `folder`, `image_folder`, `video_folder`, `other_folder`
- Proton: `proton_cli`, `proton_image_folder`, `proton_video_folder`, `proton_other_folder`
- Shared link settings: `expires`; `downloadable` applies only to Filen

If no path is configured, Filen discovery checks `filen` on `PATH`, then `~/.filen-cli/bin/filen`. Proton discovery checks `proton-drive` on `PATH`, then `~/.local/bin/proton-drive` and `~/proton-drive`. A leading `~` in a configured executable is expanded without invoking a shell. Use **Browse…** to select an executable explicitly.

Authenticate each CLI separately outside the app. For Proton Drive, the documented command is:

```bash
proton-drive auth login
```

ShareDrop does not ask for, display, or intentionally store either service's password, API key, or session token. Do not put credentials in the CLI path or destination fields.

## Interface and desktop integration

- **Share**: drag-and-drop zone, provider/category/link-expiry selectors and the Filen download option (each field explains itself via tooltip instead of a label; fields always show a current value or a placeholder), file selection, detected/manual type, destination preview, editable remote filename, upload progress, and the resulting public link. The link expiry defaults to 7 days and remembers the last used value; the provider and download preference are also saved automatically when changed. Clicking **Upload & Share** uploads directly — review the file, destination, and expiry shown on the tab first.
- **Settings**: independent Filen/Proton CLI paths and image/video/other destination folders (placeholders + tooltips instead of labels), saved with **Save settings**.
- **Activity**: operation log, with **Copy log** and **Clear log** actions.

**File-manager context menu**: the Arch and rpm packages install a KDE Purpose plugin (`packaging/purpose/`, installed to `/usr/lib/qt6/plugins/kf6/purpose/sharedropplugin.so`) that adds **Upload with ShareDrop** to Dolphin's existing **Share** submenu (alongside the other Share targets) in the right-click menu of any file. Launching this way — or via **Open With** — loads the file and shows **only a small confirmation popup** (provider, destination, expiry); the main window stays hidden. Confirming uploads in the background — the tray icon turns orange while uploading, then green when the link is ready — and cancelling a launch that was started solely for that file quits the app again. If ShareDrop is already running (even hidden in the tray), the file is forwarded to the running instance over the single-instance socket and the same popup appears there. The AppImage cannot provide the context-menu entry (Dolphin loads Purpose plugins from system plugin directories only).

**Tray icon and notifications**: a system tray icon gives quick access — left-click opens the window, right-click opens a menu with **Open ShareDrop** and **Quit**. The icon has three color states: normal **blue** when idle, **orange while an upload is running**, and **green when an upload has finished and the link is ready to copy**. Closing the window hides it to the tray (Quit lives in the tray menu); without an available tray, closing quits as usual. When an upload finishes, a notification appears — **clicking the notification copies the share link to the clipboard** instead of opening the app. Failed uploads also produce a notification. After a successful upload, the **first click on the tray icon also copies the link** (green icon, tooltip says "click to copy the link"); once copied the icon returns to blue and further tray clicks open the window as usual. A new upload re-arms the one-click copy.

**Single instance**: only one ShareDrop process runs at a time. Launching the app again (e.g. from the taskbar) while it is already running — including when it is hidden in the tray — asks the running instance to show its window and exits immediately, instead of starting a second process.

**Autostart**: the Settings tab checkbox **Start ShareDrop with the system in the background** writes a freedesktop autostart entry (`~/.config/autostart/sharedrop.desktop`) that launches the app with `--background` — the window starts hidden and only the tray icon is present (if no tray is available, the window stays visible so the app remains reachable).

The app explicitly uses Qt's `QFontDatabase.systemFont(QFontDatabase.GeneralFont)`. It does not force a Qt style, palette, stylesheet, font family, or font size. Standard Qt widgets, native drag-and-drop, and theme icons are used so KDE Plasma can supply the desktop theme.

On KDE Plasma, the app loads the system KDE platform-theme plugins when a compatible system Qt 6 is present (`create_application` in `src/sharedrop/app.py`), so it follows the desktop theme — verified on the maintainer's machine on 2026-12-26; elsewhere it keeps the bundled default look. The layout has not been visually verified with large system fonts.

The desktop entry advertises image, video, audio, text, and application MIME families. File-manager **Open With** behavior depends on the desktop environment; dropping a file or using **Browse…** works independently of that association.

## Requirements

- Linux x86_64 or aarch64.
- Rust app: a Rust toolchain (cargo) and Qt 6 development packages to build; Qt 6 runtime to run from source. The AppImage bundles Qt and needs no Qt on the target machine (see the glibc note in [docs/PACKAGING.md](docs/PACKAGING.md)).
- Python app (legacy): Python 3.10+ and PySide6-Essentials `>=6.8,<7`.
- The Filen CLI and/or Proton Drive CLI, installed and authenticated separately.

## Run from source

Rust app (primary):

```bash
cd rust
cargo build -p sharedrop-gui
./target/debug/sharedrop-gui
```

Python app (reference):

```bash
PYTHONPATH=src python3 run_sharedrop.py
```

## Build an AppImage

Rust app (primary, Qt bundled):

```bash
bash build-rust-appimage.sh
```

Runs the core tests, builds the release binary, copies the required Qt libraries/plugins/QML modules into the AppDir, and packs with `appimagetool` into `dist/ShareDrop-rust-<arch>.AppImage` (archive-verified, SHA-256 printed). Needs network access for `appimagetool`. The glibc symbol floor of the bundle is printed during the build — check it against your target machines (see [docs/PACKAGING.md](docs/PACKAGING.md)).

Python app (legacy):

```bash
bash build-appimage.sh
```

The Python script creates a clean `.build/venv`, installs dependencies, runs compilation and all tests, builds a one-file PyInstaller application, assembles an AppDir, and runs `appimagetool`, replacing `dist/ShareDrop-<architecture>.AppImage` only after archive checks pass.

Prebuilt packages for Arch and Fedora (rpm) are produced by the CI workflow on each tag, alongside the AppImage — see [docs/PACKAGING.md](docs/PACKAGING.md).

## Tests and verification status

Run the checks on the target Linux machine with:

```bash
python3 -m compileall -q src tests run_sharedrop.py
QT_QPA_PLATFORM=offscreen PYTHONPATH=src python3 -m unittest discover -s tests -v
```

The Python test files define 35 tests (core, Proton, config fallback, offscreen Qt). The Rust workspace defines 30 tests (core, config, Proton) plus four headless GUI self-tests (`--selftest-validation/worker/settings/load`). They cover command arrays, category routing, automatic detection with manual override, legacy configuration, provider switching, Proton expiration and JSON URL parsing, temporary-name staging, and failed-upload short-circuiting.

Compilation, all 32 automated tests (including from a clean checkout), and the AppImage build were run on the maintainer's machine on 2026-12-26 (Python 3.14.10, PySide6 6.12.1), and the packaged AppImage was used on the maintainer's desktop for a real Filen.io upload and public link. Exact commands, results, and remaining gaps are recorded in [VERIFICATION.md](VERIFICATION.md). Real Proton Drive operations, Filen.io failure paths, and Plasma/large-font/drag-and-drop details remain unverified for this 0.4.0 draft.

Before relying on a rebuilt AppImage, manually test both providers with non-sensitive files: each category and destination, edited remote names, same-name conflicts, expiration, existing Proton link settings, missing parent folders, drag-and-drop, settings persistence, Plasma/theme and system-font behavior, desktop association, copy/open link, and failed uploads. Test the packaged AppImage as well as a source run.

## References

- Proton Drive CLI upload: https://developer.proton.me/drive-cli/reference/filesystem-upload
- Proton Drive CLI public links: https://developer.proton.me/drive-cli/reference/sharing-set-url
- Proton Drive CLI paths: https://developer.proton.me/drive-cli/reference/paths
- Proton Drive CLI scripting: https://developer.proton.me/drive-cli/guides/scripting
- Proton Drive CLI setup and authentication: https://developer.proton.me/drive-cli/guides/get-started
- Filen CLI documentation: https://docs.filen.io/docs/cli-rs/readme/

## Security note

Public links can expose the uploaded file to anyone who has the link. Review the provider, destination, expiration, and existing link settings before confirming. Do not share CLI configuration, authentication data, tokens, or environment dumps when requesting help. See [SECURITY.md](SECURITY.md) for log-redaction and reporting guidance.

## License and repository status

ShareDrop is licensed under the GNU General Public License v3.0; see [LICENSE](LICENSE). Copyright (C) 2026 ShareDrop contributors. Development follows the branch-and-pull-request agent workflow described in [GITHUB_SETUP.md](GITHUB_SETUP.md).

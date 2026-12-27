# Packaging and releases

ShareDrop's primary app is the Rust GUI (`rust/gui`, binary `sharedrop-gui`, installed as `sharedrop`). This document describes every release format, how each is built, and the release process. `AGENTS.md` holds the agent-facing rules; `VERIFICATION.md` records what has actually been executed.

## Formats

| Format | File | Built by | Target machines |
| --- | --- | --- | --- |
| AppImage (bundled Qt) | `ShareDrop-rust-x86_64.AppImage` | `build-rust-appimage.sh` locally; CI job `appimage` | x86_64 Linux with glibc 2.44+ (see floor note below) |
| Arch package | `sharedrop-*.pkg.tar.zst` | `packaging/rust/PKGBUILD` via `makepkg`; CI job `arch` | Arch / CachyOS / Manjaro |
| Fedora package | `sharedrop-*.rpm` | `packaging/rust/sharedrop.spec` via `rpmbuild`; CI job `rpm` (fedora container) | Fedora with Qt 6 |

Flatpak and Debian packages are **not produced** (maintainer decision 2026-12-27); their packaging files remain in `packaging/rust/` (`sharedrop.flatpak.yml`, `deb/control`, `build-deb.sh`) for possible future use but are not built by CI.

The installed binary is always named `sharedrop` (matching the desktop entry, `StartupWMClass`, and the application name set in `main.rs`); the cargo target stays `sharedrop-gui`.

## AppImage (bundled Qt)

```bash
bash build-rust-appimage.sh
```

The script runs the `sharedrop-core` tests, builds the release binary, assembles an AppDir (binary, desktop entry, icon, PNG `.DirIcon` via `rsvg-convert` when available), copies the required shared libraries (glibc family excluded), Qt plugins (platformthemes excluded — the KDE theme plugin comes from the host) and QML modules into the AppDir, writes an `AppRun` that points `LD_LIBRARY_PATH`/`QT_PLUGIN_PATH`/`QML_IMPORT_PATH` at the bundle, and packs with `appimagetool` (downloaded into `.build/rust-appimage/tools/`, cached) into `dist/ShareDrop-rust-<arch>.AppImage` after an archive verification and SHA-256 printout. Bundling is manual: linuxdeployqt refuses hosts with glibc newer than 2.35.

**glibc floor:** the bundle's maximum required glibc symbol version is printed during the build. The binary itself needs GLIBC_2.39, but Arch's Qt 6.12 libraries (libQt6Qml, libQt6Gui) raise the bundle floor to **GLIBC_2.44** — the AppImage built on Arch/CachyOS rolling therefore requires glibc 2.44+ (current Arch, and distros of similar vintage). Wider compatibility requires building the binary and bundling Qt on an older-glibc image with a sufficiently new Qt (CI hardening item, not yet done).

Plasma theme integration is inside the app, not the package: `rust/gui/src/main.rs` defaults `QT_QPA_PLATFORMTHEME=kde` under Plasma and adds `/usr/lib/qt6/plugins` (platform themes) and `/usr/lib/qt6/qml` (style modules) through the Qt API when they exist. On hosts without them the app falls back to the default Qt style. No style, palette, or font is ever forced.

## Arch package

```bash
cd packaging/rust
git archive --format=tar.gz --prefix="sharedrop-1.0.0/" -o sharedrop-1.0.0.tar.gz HEAD
makepkg -sf
```

`PKGBUILD` builds from a local source tarball created with `git archive` (kept because it works for private repositories too, where anonymous tag-tarball URLs return 404). In CI the job runs in an `archlinux:base-devel` container: install the toolchain, create the tarball from the checkout, then run `makepkg` as a non-root user (makepkg refuses root) with `--nodeps` after preinstalling the build dependencies.

## Debian package

```bash
packaging/rust/build-deb.sh <version> <path-to-release-binary> <output-dir>
```

Assembles a `.deb` with `dpkg-deb` from a staging tree (binary, desktop entry, icon, `DEBIAN/control` from `packaging/rust/deb/control`). **Must be built on Debian/Ubuntu** (CI uses a `debian:trixie` container with `cargo qt6-base-dev qt6-declarative-dev cmake g++`): a binary built on Arch links a newer glibc and will not run on Debian stable. Dependencies in `control` list the Qt 6 runtime and QML module packages.

## Fedora package

```bash
packaging/rust/build-rpm.sh <version> <path-to-release-binary> <output-dir>
```

Runs `rpmbuild` with `packaging/rust/sharedrop.spec`, which packages a prebuilt binary. **Must be built on Fedora** (CI uses a `fedora` container with `cargo qt6-qtbase-devel qt6-qtdeclarative-devel cmake gcc-c++ rpm-build`) for the same glibc reason as deb.

## Flatpak

```bash
flatpak-builder --force-clean build-dir packaging/rust/sharedrop.flatpak.yml
flatpak build-bundle build-dir sharedrop.flatpak org.sharedrop.ShareDrop
```

The manifest uses the `org.kde.Platform`/`org.kde.Sdk` runtime (Qt 6 included) plus the Rust SDK extension, and builds with cargo. `build-options.build-args` shares the network so cargo can fetch crates; switching to vendored dependencies (`cargo vendor`) is the planned hardening step. Requires `flatpak-builder` and the KDE runtime (~1 GB download on first use).

## CI release workflow

`.github/workflows/release.yml` runs on every pushed tag `v*` (or manually via `workflow_dispatch` with a `version` input, which builds from `main`): the `appimage` and `arch` jobs run in `archlinux:base-devel` containers, the `rpm` job in a `fedora` container, and the `publish` job attaches all artifacts to the GitHub release `v$VERSION` with `gh release upload`. Flatpak and deb jobs were removed per maintainer decision. CI status for each job is recorded in `VERIFICATION.md` — an authored workflow is not a passing workflow.

## Release checklist

1. Maintainer confirms a real upload test through the app (recorded in `VERIFICATION.md`).
2. Bump versions: `rust/Cargo.toml` (workspace) and `rust/gui/Cargo.toml`; Python version strings too if releasing the Python app.
3. Update `VERIFICATION.md` and draft release notes listing every unrun check.
4. Run both test suites + GUI self-tests; build and boot-test the AppImage (`QT_FORCE_STDERR_LOGGING=1`, offscreen, expect exit 124 and an empty log).
5. Commit, tag `vX.Y.Z`, push the tag; watch the CI workflow.
6. `gh release create vX.Y.Z dist/ShareDrop-rust-x86_64.AppImage --title ... --notes ...` (full release only when the maintainer explicitly says so; otherwise `--prerelease`). CI attaches the remaining assets; verify each asset downloads and the AppImage boots.

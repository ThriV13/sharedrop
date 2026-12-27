#!/usr/bin/env bash
# Build a Qt-bundled AppImage of the Rust ShareDrop GUI (rust/gui).
#
# The binary links the system Qt 6; this script copies the required Qt
# libraries, plugins and QML modules into the AppDir so the AppImage runs on
# machines without Qt 6 installed. Bundling is manual (no linuxdeployqt):
# linuxdeployqt refuses hosts with glibc newer than 2.35, and the compat
# floor is fixed by the binary's own glibc symbol requirements anyway (the
# script prints the highest GLIBC version required by the bundle).
#
# Plasma theme integration lives in rust/gui/src/main.rs (system plugin and
# QML import paths are added through the Qt API when the KDE plugin exists),
# so the AppImage follows the Plasma theme on hosts that have it and falls
# back to the default Qt style elsewhere. No style or font is forced.
set -euo pipefail

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BUILD="$ROOT/.build/rust-appimage"
APP_DIR="$BUILD/AppDir"
TOOLS="$BUILD/tools"
CARGO="${CARGO:-cargo}"

case "$(uname -m)" in
  x86_64|amd64) ARCH=x86_64 ;;
  aarch64|arm64) ARCH=aarch64 ;;
  *) printf 'Unsupported architecture: %s\n' "$(uname -m)" >&2; exit 1 ;;
esac

for command in curl "$CARGO"; do
  if ! command -v "$command" >/dev/null 2>&1; then
    printf 'Required command not found: %s\n' "$command" >&2
    exit 1
  fi
done

printf '%s\n' 'Running the sharedrop-core test suite.'
env -u LD_LIBRARY_PATH "$CARGO" test --manifest-path "$ROOT/rust/Cargo.toml" -p sharedrop-core

printf '%s\n' 'Building the release binary.'
env -u LD_LIBRARY_PATH "$CARGO" build --release --manifest-path "$ROOT/rust/Cargo.toml" -p sharedrop-gui

rm -rf "$APP_DIR"
mkdir -p \
  "$APP_DIR/usr/bin" \
  "$APP_DIR/usr/lib" \
  "$APP_DIR/usr/share/applications" \
  "$APP_DIR/usr/share/icons/hicolor/scalable/apps"

# The installed binary is named "sharedrop" (matches the desktop file,
# StartupWMClass and the application name set in main.rs).
install -m 755 "$ROOT/rust/target/release/sharedrop-gui" "$APP_DIR/usr/bin/sharedrop"
install -m 644 "$ROOT/packaging/sharedrop.desktop" "$APP_DIR/usr/share/applications/sharedrop.desktop"
install -m 644 "$ROOT/packaging/sharedrop.svg" "$APP_DIR/usr/share/icons/hicolor/scalable/apps/sharedrop.svg"
ln -sfn usr/share/applications/sharedrop.desktop "$APP_DIR/sharedrop.desktop"

# appimagetool prefers a PNG .DirIcon; render one when rsvg-convert exists
# (fixes the SVG-symlink wart noted in VERIFICATION.md).
if command -v rsvg-convert >/dev/null 2>&1; then
  mkdir -p "$APP_DIR/usr/share/icons/hicolor/256x256/apps"
  rsvg-convert -w 256 -h 256 "$ROOT/packaging/sharedrop.svg" \
    -o "$APP_DIR/usr/share/icons/hicolor/256x256/apps/sharedrop.png"
  ln -sfn usr/share/icons/hicolor/256x256/apps/sharedrop.png "$APP_DIR/.DirIcon"
  ln -sfn usr/share/icons/hicolor/256x256/apps/sharedrop.png "$APP_DIR/sharedrop.png"
else
  ln -sfn usr/share/icons/hicolor/scalable/apps/sharedrop.svg "$APP_DIR/.DirIcon"
fi

printf '%s\n' 'Bundling shared libraries (glibc family excluded — it must come from the host).'
ldd "$APP_DIR/usr/bin/sharedrop" | awk '/=> \// {print $3} /^\// {print $1}' | sort -u | while read -r lib; do
  case "$lib" in
    */ld-linux*|*/libc.so*|*/libm.so*|*/libpthread*|*/libdl.so*|*/librt.so*|*/libutil.so*|*/libresolv.so*|*/libnsl.so*|*/libanl.so*)
      continue ;;
  esac
  cp -L "$lib" "$APP_DIR/usr/lib/"
done

printf '%s\n' 'Bundling Qt plugins (platformthemes excluded: the KDE theme plugin comes from the host).'
PLUGINS=/usr/lib/qt6/plugins
mkdir -p "$APP_DIR/usr/lib/qt6/plugins"
for dir in platforms platforminputcontexts iconengines imageformats xcbglintegrations \
           egldeviceintegrations wayland-shell-integration wayland-decoration-client \
           wayland-graphics-integration-client tls; do
  if [ -d "$PLUGINS/$dir" ]; then
    cp -r "$PLUGINS/$dir" "$APP_DIR/usr/lib/qt6/plugins/"
  fi
done

printf '%s\n' 'Bundling QML modules.'
QML=/usr/lib/qt6/qml
mkdir -p "$APP_DIR/usr/qml"
for dir in Qt QtQuick QtQml; do
  if [ -d "$QML/$dir" ]; then
    cp -r "$QML/$dir" "$APP_DIR/usr/qml/"
  fi
done

cat > "$APP_DIR/AppRun" <<'APPRUN'
#!/bin/sh
set -eu
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export QT_PLUGIN_PATH="$HERE/usr/lib/qt6/plugins${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}"
export QML2_IMPORT_PATH="$HERE/usr/qml${QML2_IMPORT_PATH:+:$QML2_IMPORT_PATH}"
export QML_IMPORT_PATH="$HERE/usr/qml${QML_IMPORT_PATH:+:$QML_IMPORT_PATH}"
exec "$HERE/usr/bin/sharedrop" "$@"
APPRUN
chmod +x "$APP_DIR/AppRun"

printf 'AppDir size: %s\n' "$(du -sh "$APP_DIR" | cut -f1)"
printf 'Highest glibc symbol version required by the binary and bundled libs: '
{ objdump -T "$APP_DIR/usr/bin/sharedrop"; find "$APP_DIR/usr/lib" -name "*.so*" -exec objdump -T {} \; ; } \
  2>/dev/null | grep -oE "GLIBC_[0-9.]+" | sort -V | tail -1

mkdir -p "$TOOLS"
APPIMAGETOOL="$TOOLS/appimagetool-$ARCH.AppImage"
if [[ ! -f "$APPIMAGETOOL" ]]; then
  curl -fL --retry 3 -o "$APPIMAGETOOL" \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$ARCH.AppImage"
fi
chmod +x "$APPIMAGETOOL"

mkdir -p "$ROOT/dist"
OUTPUT="$ROOT/dist/ShareDrop-rust-$ARCH.AppImage"
NEW_OUTPUT="$ROOT/dist/.ShareDrop-rust-$ARCH.new.AppImage"
rm -f "$NEW_OUTPUT"
# --appimage-extract-and-run works without FUSE (CI containers have none).
ARCH="$ARCH" env -u LD_LIBRARY_PATH "$APPIMAGETOOL" --appimage-extract-and-run "$APP_DIR" "$NEW_OUTPUT"

VERIFY="$BUILD/verify"
rm -rf "$VERIFY"
mkdir -p "$VERIFY"
(
  cd "$VERIFY"
  "$NEW_OUTPUT" --appimage-extract >/dev/null
)
test -x "$VERIFY/squashfs-root/AppRun"
test -x "$VERIFY/squashfs-root/usr/bin/sharedrop"
mv -f "$NEW_OUTPUT" "$OUTPUT"

printf '\nCreated and archive-verified: %s\n' "$OUTPUT"
sha256sum "$OUTPUT"
printf '%s\n' 'Test the GUI, Plasma theming and real uploads on your desktop before releasing.'

#!/usr/bin/env bash
set -euo pipefail

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BUILD="$ROOT/.build"
APP_DIR="$BUILD/AppDir"

case "$(uname -m)" in
  x86_64|amd64) ARCH=x86_64 ;;
  aarch64|arm64) ARCH=aarch64 ;;
  *) printf 'Unsupported architecture: %s\n' "$(uname -m)" >&2; exit 1 ;;
 esac

for command in python3 curl; do
  if ! command -v "$command" >/dev/null 2>&1; then
    printf 'Required command not found: %s\n' "$command" >&2
    exit 1
  fi
done

printf '%s\n' 'Creating a clean build environment. Internet access is required for Python packages and appimagetool.'
rm -rf "$BUILD/venv"
python3 -m venv "$BUILD/venv"
"$BUILD/venv/bin/pip" install --disable-pip-version-check -r "$ROOT/requirements-build.txt"

printf '%s\n' 'Checking Python syntax and running core plus offscreen Qt tests.'
"$BUILD/venv/bin/python" -m compileall -q "$ROOT/src" "$ROOT/tests" "$ROOT/run_filen_drop.py"
QT_QPA_PLATFORM=offscreen PYTHONPATH="$ROOT/src" \
  "$BUILD/venv/bin/python" -m unittest discover -s "$ROOT/tests" -v

# PyInstaller's PySide6 hooks collect the required Qt libraries and plugins.
"$BUILD/venv/bin/pyinstaller" \
  --noconfirm \
  --clean \
  --onefile \
  --windowed \
  --name filen-drop \
  --paths "$ROOT/src" \
  --exclude-module tkinter \
  --exclude-module PyQt5 \
  --exclude-module PyQt6 \
  --exclude-module PySide2 \
  --distpath "$BUILD/dist" \
  --workpath "$BUILD/pyinstaller" \
  "$ROOT/run_filen_drop.py"

rm -rf "$APP_DIR"
mkdir -p \
  "$APP_DIR/usr/bin" \
  "$APP_DIR/usr/share/applications" \
  "$APP_DIR/usr/share/icons/hicolor/scalable/apps"

install -m 755 "$BUILD/dist/filen-drop" "$APP_DIR/usr/bin/filen-drop"
install -m 755 "$ROOT/packaging/AppRun" "$APP_DIR/AppRun"
install -m 644 "$ROOT/packaging/filen-drop.desktop" "$APP_DIR/usr/share/applications/filen-drop.desktop"
install -m 644 "$ROOT/packaging/filen-drop.svg" "$APP_DIR/usr/share/icons/hicolor/scalable/apps/filen-drop.svg"
ln -sfn usr/share/applications/filen-drop.desktop "$APP_DIR/filen-drop.desktop"
ln -sfn usr/share/icons/hicolor/scalable/apps/filen-drop.svg "$APP_DIR/filen-drop.svg"
ln -sfn usr/share/icons/hicolor/scalable/apps/filen-drop.svg "$APP_DIR/.DirIcon"

TOOL=${APPIMAGETOOL:-"$BUILD/appimagetool-$ARCH.AppImage"}
if [[ ! -f "$TOOL" ]]; then
  curl -fL --retry 3 \
    -o "$TOOL" \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$ARCH.AppImage"
fi
chmod +x "$TOOL"

mkdir -p "$ROOT/dist"
OUTPUT="$ROOT/dist/FilenDrop-$ARCH.AppImage"
NEW_OUTPUT="$ROOT/dist/.FilenDrop-$ARCH.new.AppImage"
rm -f "$NEW_OUTPUT"
ARCH="$ARCH" "$TOOL" "$APP_DIR" "$NEW_OUTPUT"

VERIFY="$BUILD/verify"
rm -rf "$VERIFY"
mkdir -p "$VERIFY"
(
  cd "$VERIFY"
  "$NEW_OUTPUT" --appimage-extract >/dev/null
)
test -x "$VERIFY/squashfs-root/AppRun"
test -x "$VERIFY/squashfs-root/usr/bin/filen-drop"
mv -f "$NEW_OUTPUT" "$OUTPUT"

printf '\nCreated and archive-verified: %s\n' "$OUTPUT"
printf '%s\n' 'Test the GUI and real Filen.io and Proton Drive uploads on your desktop before relying on it.'

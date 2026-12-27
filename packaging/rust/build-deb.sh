#!/usr/bin/env bash
# Assemble a Debian package from a prebuilt release binary.
# Must run on Debian/Ubuntu (a binary built on Arch links a newer glibc).
# Usage: build-deb.sh <version> <path-to-release-binary> <output-dir>
set -euo pipefail

VERSION="${1:?usage: build-deb.sh <version> <binary> <output-dir>}"
BIN="${2:?usage: build-deb.sh <version> <binary> <output-dir>}"
OUT="${3:?usage: build-deb.sh <version> <binary> <output-dir>}"
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
mkdir -p \
  "$STAGE/usr/bin" \
  "$STAGE/usr/share/applications" \
  "$STAGE/usr/share/icons/hicolor/scalable/apps" \
  "$STAGE/DEBIAN"

install -m 755 "$BIN" "$STAGE/usr/bin/sharedrop"
install -m 644 "$ROOT/packaging/sharedrop.desktop" "$STAGE/usr/share/applications/sharedrop.desktop"
install -m 644 "$ROOT/packaging/sharedrop.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/sharedrop.svg"

ARCH=$(dpkg --print-architecture)
sed -e "s/^Version:.*/Version: $VERSION/" \
    -e "s/^Architecture:.*/Architecture: $ARCH/" \
    "$ROOT/packaging/rust/deb/control" > "$STAGE/DEBIAN/control"

mkdir -p "$OUT"
dpkg-deb --build --root-owner-group "$STAGE" "$OUT/sharedrop_${VERSION}_${ARCH}.deb"
printf 'Created: %s\n' "$OUT/sharedrop_${VERSION}_${ARCH}.deb"

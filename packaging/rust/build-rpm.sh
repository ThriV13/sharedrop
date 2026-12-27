#!/usr/bin/env bash
# Build an RPM from a prebuilt release binary using sharedrop.spec.
# Must run on Fedora (a binary built on Arch links a newer glibc).
# Usage: build-rpm.sh <version> <path-to-release-binary> <output-dir>
set -euo pipefail

VERSION="${1:?usage: build-rpm.sh <version> <binary> <output-dir>}"
BIN="$(realpath "${2:?usage: build-rpm.sh <version> <binary> <output-dir>}")"
OUT="${3:?usage: build-rpm.sh <version> <binary> <output-dir>}"
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
cp "$ROOT/packaging/sharedrop.desktop" "$ROOT/packaging/sharedrop-servicemenu.desktop" "$ROOT/packaging/sharedrop.svg" "$ROOT/LICENSE" "$WORK/SOURCES/"
cp "$ROOT/packaging/rust/sharedrop.spec" "$WORK/SPECS/"

rpmbuild -bb \
  --define "_topdir $WORK" \
  --define "ver $VERSION" \
  --define "binary $BIN" \
  "$WORK/SPECS/sharedrop.spec"

mkdir -p "$OUT"
find "$WORK/RPMS" -name "*.rpm" -exec cp {} "$OUT/" \;
printf 'Created RPM(s) in: %s\n' "$OUT"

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
cp "$ROOT/packaging/sharedrop.desktop" "$ROOT/packaging/sharedrop.svg" "$ROOT/LICENSE" "$WORK/SOURCES/"
cp "$ROOT/packaging/rust/sharedrop.spec" "$WORK/SPECS/"
cp -r "$ROOT/packaging/purpose" "$WORK/purpose-src"

# Build the Purpose plugin on this machine (Fedora glibc); a plugin built on
# Arch cannot ship in the rpm. Requires cmake, gcc-c++, kf6-purpose-devel and
# kf6-kcoreaddons-devel (installed by the release workflow).
cmake -S "$WORK/purpose-src" -B "$WORK/purpose-build" -DCMAKE_BUILD_TYPE=Release
cmake --build "$WORK/purpose-build"

rpmbuild -bb \
  --define "_topdir $WORK" \
  --define "ver $VERSION" \
  --define "binary $BIN" \
  --define "plugin $WORK/purpose-build/sharedropplugin.so" \
  "$WORK/SPECS/sharedrop.spec"

mkdir -p "$OUT"
find "$WORK/RPMS" -name "*.rpm" -exec cp {} "$OUT/" \;
printf 'Created RPM(s) in: %s\n' "$OUT"

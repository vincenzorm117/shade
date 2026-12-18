#!/usr/bin/env bash
# Builds a release arm64 binary with Cargo and assembles a signed .app bundle.
#
# Usage: Scripts/build-app.sh [version] [build-number]
# Environment:
#   CONFIG         path to a config.env (default: Scripts/config.env)
#   OUTPUT_DIR     where the .app is written (default: build)
#   SIGN_IDENTITY  codesign identity (default: "-" for ad-hoc)
#   CARGO_BUILD_FLAGS  extra flags for `cargo build` (e.g. "--locked")
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
# shellcheck source=/dev/null
source "${CONFIG:-$ROOT/Scripts/config.env}"

VERSION="${1:-0.0.0}"
BUILD="${2:-1}"
OUTPUT_DIR="${OUTPUT_DIR:-$ROOT/build}"
SIGN_IDENTITY="${SIGN_IDENTITY:--}"
APP="$OUTPUT_DIR/$APP_NAME.app"

echo "==> Building $EXECUTABLE_NAME $VERSION ($BUILD) for arm64"
TARGET=aarch64-apple-darwin
# shellcheck disable=SC2206 # flags are intentionally word-split
BUILD_ARGS=(--release --target "$TARGET" ${CARGO_BUILD_FLAGS:-})
# The oldest macOS the binary says it runs on, as in the Info.plist.
MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS" cargo build "${BUILD_ARGS[@]}" --bin "$EXECUTABLE_NAME"
BIN_DIR="${CARGO_TARGET_DIR:-$ROOT/target}/$TARGET/release"

echo "==> Assembling $APP"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN_DIR/$EXECUTABLE_NAME" "$APP/Contents/MacOS/$EXECUTABLE_NAME"

sed -e "s|__APP_NAME__|$APP_NAME|g" \
    -e "s|__EXECUTABLE_NAME__|$EXECUTABLE_NAME|g" \
    -e "s|__BUNDLE_ID__|$BUNDLE_ID|g" \
    -e "s|__VERSION__|$VERSION|g" \
    -e "s|__BUILD__|$BUILD|g" \
    -e "s|__MIN_MACOS__|$MIN_MACOS|g" \
    -e "s|__CATEGORY__|$CATEGORY|g" \
    -e "s|__COPYRIGHT__|$COPYRIGHT|g" \
    Packaging/Info.plist.template > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist" >/dev/null
printf 'APPL????' > "$APP/Contents/PkgInfo"

if [[ -d "$RESOURCES_DIR" ]]; then
  # Copy resources (lproj folders, plists, rtf) without hidden files.
  rsync -a --exclude '.*' "$RESOURCES_DIR/" "$APP/Contents/Resources/"
fi
if [[ -f "$ICON_FILE" ]]; then
  cp "$ICON_FILE" "$APP/Contents/Resources/AppIcon.icns"
fi

echo "==> Signing with identity '$SIGN_IDENTITY'"
# Notarization requires a secure timestamp, which ad-hoc signatures can't have.
if [[ "$SIGN_IDENTITY" == "-" ]]; then TIMESTAMP=--timestamp=none; else TIMESTAMP=--timestamp; fi
codesign --force --options runtime "$TIMESTAMP" --sign "$SIGN_IDENTITY" "$APP"
codesign --verify --strict --verbose=1 "$APP"

echo "==> Built $APP"

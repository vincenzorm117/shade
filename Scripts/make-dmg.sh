#!/usr/bin/env bash
# Packs an app into a compressed disk image with a shortcut to /Applications.
#
# Usage: Scripts/make-dmg.sh <path/to/Some.app> <output.dmg>
# Environment:
#   SIGN_IDENTITY  codesign identity for the image (default: none)
set -euo pipefail

if [[ $# -ne 2 || ! -d "$1" ]]; then
  echo "usage: $0 <path/to/Some.app> <output.dmg>" >&2
  exit 64
fi
APP="$1"
DMG="$2"
NAME="$(basename "$APP" .app)"

STAGING="$(mktemp -d)"
trap 'rm -rf "$STAGING"' EXIT
ditto "$APP" "$STAGING/$NAME.app"
ln -s /Applications "$STAGING/Applications"

mkdir -p "$(dirname "$DMG")"
# hdiutil occasionally fails with "Resource busy" on build machines.
for attempt in 1 2 3; do
  if hdiutil create -volname "$NAME" -srcfolder "$STAGING" -fs HFS+ -format UDZO -ov -quiet "$DMG"; then
    break
  elif [[ $attempt -eq 3 ]]; then
    echo "error: hdiutil couldn't create $DMG" >&2
    exit 1
  fi
  sleep 5
done

if [[ -n "${SIGN_IDENTITY:-}" && "$SIGN_IDENTITY" != "-" ]]; then
  codesign --force --timestamp --sign "$SIGN_IDENTITY" "$DMG"
fi
hdiutil verify -quiet "$DMG"
echo "==> Built $DMG"

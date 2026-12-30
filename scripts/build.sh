#!/bin/sh
# Build glide, assemble dist/Glide Clean Speech.app with its icon, and code-sign it with a
# stable identity so macOS privacy grants (screen, mic, camera, speech)
# survive rebuilds. Usage: scripts/build.sh   (PROFILE=debug for a debug build)
# FEATURES=ios-capture scripts/build.sh restores iPhone/iPad capture for a unique build.
set -eu
cd "$(dirname "$0")/.."
PROFILE="${PROFILE:-release}"
. scripts/env.sh
if [ "$PROFILE" = release ]; then
  if [ -n "${FEATURES:-}" ]; then cargo build --release --features "$FEATURES"; else cargo build --release; fi
else
  if [ -n "${FEATURES:-}" ]; then cargo build --features "$FEATURES"; else cargo build; fi
fi
BIN="$CARGO_TARGET_DIR/$PROFILE/glide"
APP="dist/Glide Clean Speech.app"
STAGE="dist/.Glide Clean Speech.app.new"
# Build the bundle beside the old one and swap it in, so a running copy keeps
# its executable until it quits.
rm -rf "$STAGE"
mkdir -p "$STAGE/Contents/MacOS" "$STAGE/Contents/Resources/Fonts"
[ ! -d licenses ] || cp -R licenses "$STAGE/Contents/Resources/"
cp support/Info.plist "$STAGE/Contents/Info.plist"
cp "$BIN" "$STAGE/Contents/MacOS/Glide"
cp assets/fonts/*.ttf assets/fonts/OFL.txt "$STAGE/Contents/Resources/Fonts/"
ICONSET="$CARGO_TARGET_DIR/AppIcon.iconset"
rm -rf "$ICONSET"
"$BIN" icon "$ICONSET" >/dev/null
iconutil -c icns -o "$STAGE/Contents/Resources/AppIcon.icns" "$ICONSET"
IDENTITY="${GLIDE_SIGN_IDENTITY:-$(security find-identity -v -p codesigning | awk -F'"' '/Apple Development|Developer ID Application/ {print $2; exit}')}"
if [ -z "$IDENTITY" ]; then
  # Ad-hoc signatures are otherwise known by their hash, which changes on
  # every build, so a granted permission stops matching the new build (it
  # shows as on in System Settings yet Glide keeps asking). Requiring only
  # the identifier keeps grants across rebuilds.
  echo "note: no signing identity found; ad-hoc signing with a stable requirement" >&2
  codesign --force --sign - --identifier design.emanuellikes.glide.cleanspeech \
    -r='designated => identifier "design.emanuellikes.glide.cleanspeech"' "$STAGE"
else
  codesign --force --sign "$IDENTITY" --identifier design.emanuellikes.glide.cleanspeech "$STAGE"
fi
codesign --verify --strict "$STAGE"
rm -rf "$APP.old"
[ -d "$APP" ] && mv "$APP" "$APP.old"
mv "$STAGE" "$APP"
rm -rf "$APP.old"
codesign --verify --strict "$APP"
ln -sf "Glide Clean Speech.app/Contents/MacOS/Glide" dist/glide
echo "built $APP (signed: ${IDENTITY:-ad-hoc})"
echo "open:  open $APP      cli: dist/glide --help"

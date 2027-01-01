#!/usr/bin/env bash
# Builds dist/<bin>-macos-universal.zip, an ad-hoc signed app for Apple silicon and Intel.
set -euo pipefail
cd "$(dirname "$0")/../.."
. packaging/app.env
export MACOSX_DEPLOYMENT_TARGET=11.0
export LTF_PACKAGED=1 # may update itself

arm=aarch64-apple-darwin
intel=x86_64-apple-darwin
rustup target add "$arm" "$intel"
cargo build --release --locked -p "$BIN" --target "$arm" --target "$intel"

app="target/package/$TITLE.app"
rm -rf target/package
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" target/package/icon.iconset dist
lipo -create "target/$arm/release/$BIN" "target/$intel/release/$BIN" \
  -output "$app/Contents/MacOS/$BIN"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" packaging/icons/icon-macos.png \
    --out "target/package/icon.iconset/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size * 2))" "$((size * 2))" packaging/icons/icon-macos.png \
    --out "target/package/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns target/package/icon.iconset -o "$app/Contents/Resources/icon.icns"
cp ../LICENSE.md "$app/Contents/Resources/"
version=$(cargo pkgid -p "$BIN" | sed 's/.*[#@]//')
sed -e "s/@BIN@/$BIN/g" -e "s/@TITLE@/$TITLE/g" -e "s/@VERSION@/$version/g" \
  packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

codesign --force --sign - "$app"
codesign --verify --strict --verbose=2 "$app"
lipo -info "$app/Contents/MacOS/$BIN"
rm -f "dist/$BIN-macos-universal.zip"
ditto -c -k --keepParent "$app" "dist/$BIN-macos-universal.zip"
ls -l dist

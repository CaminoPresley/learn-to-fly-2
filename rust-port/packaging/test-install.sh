#!/usr/bin/env bash
# Installs the package in dist/ with install.sh from a local server, waits for the game it starts
# to save a screenshot, lets it update itself, updates with the installer, then uninstalls. It installs into your real home directory.
set -euo pipefail
cd "$(dirname "$0")/.."
. packaging/app.env

if [ "$(uname)" = Darwin ]; then
  installed="$HOME/Applications/$TITLE.app"
  binary="$installed/Contents/MacOS/$BIN"
  sums() { shasum -a 256 "$@"; }
else
  installed="$HOME/.local/bin/$BIN"
  binary=$installed
  data=${XDG_DATA_HOME:-$HOME/.local/share}
  sums() { sha256sum "$@"; }
fi
if [ -e "$installed" ]; then
  echo "$installed already exists: uninstall it first" >&2
  exit 1
fi

work=$(mktemp -d)
mkdir -p target/smoke
shot=$PWD/target/smoke/screenshot.png
log=$PWD/target/smoke/game.log
rm -f "$shot" "$log"
cp dist/"$BIN"-* "$work"
(cd "$work" && sums "$BIN"-* > SHA256SUMS)
port=${PORT:-8765}
python3 -m http.server "$port" --bind 127.0.0.1 --directory "$work" >/dev/null 2>&1 &
server=$!
trap 'kill $server; rm -rf "$work"; [ "$(uname)" != Darwin ] || launchctl unsetenv LTF_SHOT LTF_SHOT_WINDOW' EXIT
until curl -fs "http://127.0.0.1:$port/" >/dev/null; do sleep 0.2; done
export LTF_BASE_URL=http://127.0.0.1:$port

echo "== A bad checksum must stop the install"
cp "$work/SHA256SUMS" "$work/good"
sed 's/^......../00000000/' "$work/good" > "$work/SHA256SUMS"
if LTF_NO_START=1 sh < install.sh; then
  echo "install.sh accepted a bad checksum" >&2
  exit 1
fi
[ ! -e "$installed" ]
mv "$work/good" "$work/SHA256SUMS"

echo "== Install and start"
# `open` starts apps through launchd, which does not pass on this shell's environment.
[ "$(uname)" != Darwin ] || launchctl setenv LTF_SHOT "$shot" LTF_SHOT_WINDOW 1
LTF_SHOT_WINDOW=1 LTF_SHOT=$shot LTF_LOG=$log sh < install.sh
for _ in $(seq 240); do
  [ ! -s "$shot" ] || break
  sleep 0.5
done
sleep 2
[ ! -f "$log" ] || cat "$log"
file "$shot" | grep "PNG image"
# An empty picture of this size is only a few kilobytes.
[ "$(wc -c < "$shot")" -gt 40000 ]
if [ -f "$log" ] && grep -q ERROR "$log"; then
  echo "the game reported errors" >&2
  exit 1
fi
if pgrep -x "$BIN"; then
  echo "the game did not quit" >&2
  exit 1
fi

echo "== The game updates itself"
[ "$("$binary" --version)" = "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)" ]
# The game starts a new version with --version before it takes it.
next() {
  printf '#!/bin/sh\n[ "$*" != --version ] || echo 99.0.0\n' > "$1"
  chmod +x "$1"
}
packaged=$(sums < "$binary")
release=$work/download/v99.0.0
mkdir -p "$release" "$work/latest/download"
echo 99.0.0 > "$work/latest/download/VERSION"
if [ "$(uname)" = Darwin ]; then
  package=$BIN-macos-universal.zip
  mkdir -p "$work/next/$TITLE.app/Contents/MacOS"
  next "$work/next/$TITLE.app/Contents/MacOS/$BIN"
  ditto -c -k --keepParent "$work/next/$TITLE.app" "$release/$package"
else
  package=$BIN-linux-x64.tar.gz
  mkdir -p "$work/next/$BIN"
  next "$work/next/$BIN/$BIN"
  tar -C "$work/next" -czf "$release/$package" "$BIN"
fi
(cd "$release" && sums "$package" > SHA256SUMS)
LTF_DATA=$work/data LTF_UPDATE_URL=$LTF_BASE_URL "$binary" &
game=$!
for _ in $(seq 120); do
  ! grep -qs "|| echo 99.0.0" "$binary" || break
  sleep 0.5
done
grep "|| echo 99.0.0" "$binary"
sleep 1
[ -z "$(find "$(dirname "$installed")" -maxdepth 1 -name ".$BIN-update-*")" ]
kill "$game" # which must still be running
wait "$game" || true

echo "== Update"
LTF_NO_START=1 sh < install.sh
[ "$(sums < "$binary")" = "$packaged" ]
[ -x "$binary" ]
if [ "$(uname)" = Darwin ]; then
  codesign --verify --deep --strict "$installed"
  leftovers=$(find "$HOME/Applications" -maxdepth 1 -name ".$BIN.*")
else
  desktop-file-validate "$data/applications/$BIN.desktop"
  leftovers=$(find "$HOME/.local/bin" "$data" -name "*$BIN*.new")
fi
[ -z "$leftovers" ]

echo "== Uninstall"
LTF_UNINSTALL=1 sh < install.sh
[ ! -e "$installed" ]
if [ "$(uname)" != Darwin ]; then
  for file in applications/$BIN.desktop icons/hicolor/512x512/apps/$BIN.png doc/$BIN; do
    [ ! -e "$data/$file" ]
  done
fi
echo "All good"

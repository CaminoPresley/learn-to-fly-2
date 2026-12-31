#!/bin/sh
# Installs or updates Learn to Fly 2 on macOS or Linux for the current user, then starts it:
#
#   curl -fsSL https://raw.githubusercontent.com/CaminoPresley/learn-to-fly-2/main/rust-port/install.sh | sh
#
# Settings go before `sh`, for example `... | LTF_UNINSTALL=1 sh`:
#   LTF_UNINSTALL=1    remove the game (saves are kept)
#   LTF_NO_START=1     install without starting the game
#   LTF_VERSION=0.1.0  install that release instead of the latest
#   LTF_BASE_URL=...   download the files from this URL instead of GitHub
#   LTF_LOG=...        Linux: write the game's output to this file
set -eu

bin=learn-to-fly-2
title="Learn to Fly 2"
comment="Teach a penguin to fly"
releases=https://github.com/CaminoPresley/learn-to-fly-2/releases

fail() {
  echo "$title: $*" >&2
  exit 1
}

fetch() {
  if command -v curl >/dev/null; then
    curl -fL --retry 3 --progress-bar -o "$2" "$1"
  else
    wget -q -O "$2" "$1"
  fi || fail "could not download $1"
}

sha256() {
  if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1
}

# Runs only once the whole script has arrived, so a dropped connection cannot half-install.
main() {
  [ "$(id -u)" != 0 ] || fail "run this as your normal user, without sudo"
  data=${XDG_DATA_HOME:-$HOME/.local/share}
  case "$(uname -s) $(uname -m)" in
    Darwin*) asset=$bin-macos-universal.zip ;;
    "Linux x86_64") asset=$bin-linux-x64.tar.gz ;;
    *) fail "no build for $(uname -s) $(uname -m)" ;;
  esac
  app="$HOME/Applications/$title.app"
  exe="$HOME/.local/bin/$bin"
  entry="$data/applications/$bin.desktop"
  icon="$data/icons/hicolor/512x512/apps/$bin.png"
  license="$data/doc/$bin/LICENSE.md"

  if [ -n "${LTF_UNINSTALL:-}" ]; then
    if [ "$(uname -s)" = Darwin ]; then
      rm -rf "$app"
    else
      rm -f "$exe" "$entry" "$icon" "$license"
      rmdir "$data/doc/$bin" 2>/dev/null || true
    fi
    echo "$title is uninstalled. Your saves were kept."
    return
  fi

  if [ -n "${LTF_BASE_URL:-}" ]; then
    url=${LTF_BASE_URL%/}
  elif [ -n "${LTF_VERSION:-}" ]; then
    url=$releases/download/v${LTF_VERSION#v}
  else
    url=$releases/latest/download
  fi

  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  echo "Downloading $title..."
  fetch "$url/SHA256SUMS" "$tmp/SHA256SUMS"
  fetch "$url/$asset" "$tmp/$asset"
  want=$(awk -v name="$asset" '$2 == name { print $1 }' "$tmp/SHA256SUMS")
  [ -n "$want" ] || fail "SHA256SUMS does not list $asset"
  [ "$(sha256 "$tmp/$asset")" = "$want" ] || fail "$asset does not match its checksum, so nothing was installed"

  if [ "$(uname -s)" = Darwin ]; then
    ditto -x -k "$tmp/$asset" "$tmp/out"
    mkdir -p "$HOME/Applications"
    rm -rf "$app"
    mv "$tmp/out/$title.app" "$app"
    echo "Installed $app"
    [ -n "${LTF_NO_START:-}" ] || open "$app"
    return
  fi

  tar -xzf "$tmp/$asset" -C "$tmp"
  mkdir -p "$HOME/.local/bin" "$data/applications" "${icon%/*}" "${license%/*}"
  # Moving into place replaces the file even while an old copy of the game is running.
  chmod 755 "$tmp/$bin/$bin"
  mv -f "$tmp/$bin/$bin" "$exe"
  mv -f "$tmp/$bin/icon.png" "$icon"
  mv -f "$tmp/$bin/LICENSE.md" "$license"
  cat > "$entry" <<EOF
[Desktop Entry]
Type=Application
Name=$title
Comment=$comment
Exec="$exe"
Icon=$icon
Categories=Game;ArcadeGame;
StartupWMClass=$bin
EOF
  echo "Installed $title. Find it in your applications menu, or run $exe"
  if [ -n "${LTF_NO_START:-}" ]; then
    return
  elif [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    echo "No desktop session here, so the game was not started."
  else
    nohup "$exe" >"${LTF_LOG:-/dev/null}" 2>&1 </dev/null &
  fi
}

main

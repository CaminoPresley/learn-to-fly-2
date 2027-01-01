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

# Copies beside the target, then swaps, so the old version stays until the new one is complete.
# This works even while the old one is running.
place() {
  cp "$1" "$2.new" && chmod "$3" "$2.new" && mv -f "$2.new" "$2" || fail "could not write $2"
}

# Removes the working files, and puts the old Mac app back if the swap did not finish.
cleanup() {
  if [ -n "$stage" ] && [ -e "$stage/old.app" ] && [ ! -e "$app" ]; then
    mv "$stage/old.app" "$app"
  fi
  rm -rf "$tmp" ${stage:+"$stage"}
}

# Whether to start the game now.
wants_start() {
  [ -z "${LTF_NO_START:-}" ] || return 1
  if pgrep -u "$(id -u)" -x "$bin" >/dev/null 2>&1; then
    echo "$title is still running. Close it and start it again to play this version."
    return 1
  fi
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
      beside="$HOME/Applications"
    else
      rm -f "$exe" "$entry" "$icon" "$license"
      beside="$HOME/.local/bin"
      rmdir "$data/doc/$bin" 2>/dev/null || true
    fi
    # What an update that was cut short left behind.
    for mark in "$beside/.$bin-update-"*/made-by-the-updater; do
      [ ! -f "$mark" ] || rm -rf "${mark%/*}"
    done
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

  stage=
  tmp=$(mktemp -d)
  trap cleanup EXIT
  trap 'exit 1' HUP INT TERM
  echo "Downloading $title..."
  fetch "$url/SHA256SUMS" "$tmp/SHA256SUMS"
  fetch "$url/$asset" "$tmp/$asset"
  want=$(awk -v name="$asset" '$2 == name { print $1 }' "$tmp/SHA256SUMS")
  [ -n "$want" ] || fail "SHA256SUMS does not list $asset"
  [ "$(sha256 "$tmp/$asset")" = "$want" ] || fail "$asset does not match its checksum, so nothing was installed"

  if [ "$(uname -s)" = Darwin ]; then
    mkdir -p "$HOME/Applications"
    stage=$(mktemp -d "$HOME/Applications/.$bin.XXXXXX")
    ditto -x -k "$tmp/$asset" "$stage"
    [ ! -e "$app" ] || mv "$app" "$stage/old.app"
    mv "$stage/$title.app" "$app" || fail "could not write $app"
    echo "Installed $app"
    if wants_start; then open "$app"; fi
    return
  fi

  tar -xzf "$tmp/$asset" -C "$tmp"
  missing=$(ldd "$tmp/$bin/$bin" 2>&1 | grep "not found" || true)
  [ -z "$missing" ] || fail "this system lacks something the game needs, so nothing was installed:
$missing"
  mkdir -p "$HOME/.local/bin" "$data/applications" "${icon%/*}" "${license%/*}"
  # A desktop entry unescapes strings first and then the quoted command.
  quoted=$(printf '%s' "$exe" | sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g' -e 's/%/%%/g')
  cat > "$tmp/entry" <<EOF
[Desktop Entry]
Type=Application
Name=$title
Comment=$comment
Exec="$quoted"
Icon=$(printf '%s' "$icon" | sed 's/\\/\\\\/g')
Categories=Game;ArcadeGame;
StartupWMClass=$bin
EOF
  place "$tmp/$bin/$bin" "$exe" 755
  place "$tmp/$bin/icon.png" "$icon" 644
  place "$tmp/$bin/LICENSE.md" "$license" 644
  place "$tmp/entry" "$entry" 644
  echo "Installed $title. Find it in your applications menu, or run $exe"
  if ! wants_start; then
    return
  elif [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    echo "No desktop session here, so the game was not started."
  else
    log=${LTF_LOG:-$tmp/log}
    nohup "$exe" >"$log" 2>&1 </dev/null &
    sleep 2
    if ! kill -0 $! 2>/dev/null && ! wait $!; then
      tail -n 20 "$log" >&2
      fail "the game is installed but could not start"
    fi
  fi
}

main

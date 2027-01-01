#!/usr/bin/env bash
# Builds dist/<bin>-linux-x64.tar.gz. Needs Docker and the Rust toolchain.
set -euo pipefail
cd "$(dirname "$0")/../.."
. packaging/app.env

repo=$(cd .. && pwd)
sysroot=$(rustc --print sysroot)
cargo_home=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$cargo_home/registry"
docker build -t ltf-linux-build packaging/linux
# Same paths inside and out, so cached builds stay valid.
docker run --rm --user "$(id -u):$(id -g)" \
  -v "$repo:$repo" -v "$sysroot:$sysroot:ro" -v "$cargo_home/registry:$cargo_home/registry" \
  -e HOME=/tmp -e CARGO_HOME="$cargo_home" -e CARGO_INCREMENTAL=0 -e CARGO_TERM_COLOR -e LTF_PACKAGED=1 \
  -e PATH="$sysroot/bin:/usr/bin:/bin" -w "$PWD" ltf-linux-build \
  cargo build --release --locked -p "$BIN"

stage=target/package/$BIN
rm -rf target/package
mkdir -p "$stage" dist
install -m 755 "target/release/$BIN" "$stage/$BIN"
install -m 644 packaging/icons/icon.png ../LICENSE.md "$stage/"
tar -C target/package --owner=0 --group=0 -czf "dist/$BIN-linux-x64.tar.gz" "$BIN"
ls -l dist

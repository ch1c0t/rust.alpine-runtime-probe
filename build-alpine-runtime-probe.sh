#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
shared=${1:-/mnt/shared/alpine/runtime-probe}
output=/tmp/alpine-runtime-probe

apk add --no-cache rust binutils
rustc -vV
version=$(rustc --version)
host=$(rustc -vV | sed -n 's/^host: //p')
RUSTC_VERSION="$version" RUSTC_HOST="$host" \
  rustc --edition=2021 -C opt-level=1 \
  -C target-feature=+crt-static "$root/src/main.rs" -o "$output"

if readelf -l "$output" | grep -q INTERP; then
  echo "ERROR: ELF interpreter found" >&2
  exit 1
fi
if readelf -d "$output" 2>/dev/null | grep -q NEEDED; then
  echo "ERROR: dynamic dependency found" >&2
  exit 1
fi
mkdir -p "$shared"
install -m 755 "$output" "$shared/alpine-runtime-probe"
install -m 755 "$output" /usr/local/bin/alpine-runtime-probe
echo "Static Rust probe installed."
readelf -h "$output" | grep -E 'Class:|Machine:'
sha256sum "$output"

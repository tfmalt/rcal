#!/usr/bin/env bash
set -euo pipefail

main() {
  local revision=581cc8f833a700a0c1edafdbb41c156bfd0cd51b
  local checksum=1aba301c8f61b66e0e72fc267b5913a169578b87168109894eb1052262cc067f

  if ! command -v cargo >/dev/null; then
    echo "rcal requires Cargo. Install Rust from https://rustup.rs/ and try again." >&2
    exit 1
  fi

  workdir=$(mktemp -d "${TMPDIR:-/tmp}/rcal.XXXXXXXX")
  trap 'rm -rf "$workdir"' EXIT
  cd "$workdir"
  curl -fsSL "https://github.com/tfmalt/rcal/archive/$revision.tar.gz" -o rcal.tar.gz
  if command -v sha256sum >/dev/null; then
    echo "$checksum  rcal.tar.gz" | sha256sum -c -
  else
    echo "$checksum  rcal.tar.gz" | shasum -a 256 -c -
  fi
  tar -xzf rcal.tar.gz
  cargo install --locked --path "rcal-$revision"
}

main

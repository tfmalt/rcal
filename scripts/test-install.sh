#!/usr/bin/env bash
set -euo pipefail

export DIST="$PWD/dist"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export RCAL_INSTALL_DIR="$tmp/test bin"
archive=$(basename "$DIST"/*.tar.gz)
(cd "$DIST" && shasum -a 256 "$archive") > "$tmp/SHA256SUMS"
export tmp

# Serve only the two expected GitHub downloads from local files.
curl() {
  case "$2" in
    https://github.com/tfmalt/rcal/releases/latest/download/SHA256SUMS)
      cp "$tmp/SHA256SUMS" "$4" ;;
    https://github.com/tfmalt/rcal/releases/download/"$GITHUB_REF_NAME"/*)
      cp "$DIST/${2##*/}" "$4" ;;
    *) return 1 ;;
  esac
}
export -f curl
bash < install.sh
cmp "$RCAL_INSTALL_DIR/rcal" "target/$TARGET/release/rcal"

printf '%064d  %s\n' 0 "$archive" > "$tmp/SHA256SUMS"
if bash < install.sh; then
  echo "Installer accepted an invalid checksum" >&2
  exit 1
fi
cmp "$RCAL_INSTALL_DIR/rcal" "target/$TARGET/release/rcal"

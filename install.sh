#!/usr/bin/env bash
set -euo pipefail

main() {
  local releases=https://github.com/tfmalt/rcal/releases
  local dest=${RCAL_INSTALL_DIR:-"$HOME/.local/bin"}
  local arch os target archive tag
  case "$(uname -m)" in
    x86_64|amd64) arch=x86_64 ;;
    arm64|aarch64) arch=aarch64 ;;
    *) echo "Unsupported architecture: $(uname -m)" >&2; exit 1 ;;
  esac
  case "$(uname -s)" in
    Darwin) os=apple-darwin ;;
    Linux) os=unknown-linux-musl ;;
    *) echo "Unsupported OS: $(uname -s)" >&2; exit 1 ;;
  esac
  target=$arch-$os

  mkdir -p "$dest"
  cd "$dest"
  workdir=$(mktemp -d .rcal.XXXXXXXX)
  trap 'rm -rf "$workdir"' EXIT
  curl -fsSL "$releases/latest/download/SHA256SUMS" -o "$workdir/SHA256SUMS"
  # Pin the download to the release named in the checksum file.
  archive=$(awk -v suffix="-$target.tar.gz" 'index($2, suffix) {print $2}' "$workdir/SHA256SUMS")
  if [[ ! $archive =~ ^rcal-(v[0-9]+\.[0-9]+\.[0-9]+)-$target\.tar\.gz$ ]]; then
    echo "No unique rcal archive for $target in SHA256SUMS" >&2
    exit 1
  fi
  tag=${BASH_REMATCH[1]}
  curl -fsSL "$releases/download/$tag/$archive" -o "$workdir/$archive"
  awk -v file="$archive" '$2 == file {print $1 "  " file}' "$workdir/SHA256SUMS" > "$workdir/check"
  if command -v sha256sum >/dev/null; then
    (cd "$workdir" && sha256sum -c check)
  else
    (cd "$workdir" && shasum -a 256 -c check)
  fi
  tar -xzf "$workdir/$archive" -C "$workdir" rcal
  chmod 755 "$workdir/rcal"
  mv -f "$workdir/rcal" ./rcal
  echo "Installed rcal $tag to $PWD/rcal"
  case ":$PATH:" in
    *":$PWD:"*) ;;
    *) printf "Add this directory to your PATH: export PATH=%q:\$PATH\n" "$PWD" ;;
  esac
}

main

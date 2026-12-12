#!/usr/bin/env bash
set -euo pipefail

tag=$1
target=$2
mkdir -p dist
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp "target/$target/release/rcal" LICENSE "$stage/"
[[ $("$stage/rcal" --version) == "rcal ${tag#v}" ]]
"$stage/rcal" --man > "$stage/rcal.1"
"$stage/rcal" --completions bash > "$stage/rcal.bash"
"$stage/rcal" --completions fish > "$stage/rcal.fish"
"$stage/rcal" --completions zsh > "$stage/_rcal"
COPYFILE_DISABLE=1 tar -czf "dist/rcal-$tag-$target.tar.gz" -C "$stage" \
  rcal LICENSE rcal.1 rcal.bash rcal.fish _rcal

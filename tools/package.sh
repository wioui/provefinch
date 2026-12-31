#!/usr/bin/env bash
# Build what a release holds for one system, in dist/: an archive of the program.
#
#   tools/package.sh aarch64-apple-darwin
set -euo pipefail

target=${1:?usage: tools/package.sh <target>}
cd "$(dirname "$0")/.."
tools/licenses.sh
cargo build --release --locked --target "$target"
mkdir -p dist

# One folder on top, with rights of its own: an archive that holds "." gives the rights of a temporary
# folder to the place where somebody opens it.
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
top="provefinch-$version-$target"
install -d -m 0755 "$folder/$top"
install -m 0755 "target/$target/release/provefinch" "$folder/$top"
install -m 0644 LICENSE LICENSE-THIRD-PARTY.txt "$folder/$top"
# It belongs to root. With the number of the user of the CI, somebody who opens it as root would give the
# program to whoever has this number there.
owner=(--owner=root:0 --group=root:0)
if [[ $(tar --version) == bsdtar* ]]; then
  owner=(--uid 0 --uname root --gid 0 --gname root)
fi
# Without the second files that a Mac adds.
COPYFILE_DISABLE=1 tar -czf "dist/provefinch-$target.tar.gz" "${owner[@]}" -C "$folder" "$top"

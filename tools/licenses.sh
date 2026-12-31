#!/usr/bin/env bash
# Write LICENSE-THIRD-PARTY.txt: the licences of the libraries inside the program, each text once.
set -euo pipefail

folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
cargo vendor --locked "$folder/all" >/dev/null 2>&1

cd "$folder/all"
find . -mindepth 2 -maxdepth 2 -type f \
  \( -iname 'licen[sc]e*' -o -iname 'copying*' -o -iname 'notice*' -o -iname 'unlicense*' \) |
  sort | while read -r file; do
  name=$(git hash-object "$file")
  cp "$file" "$folder/$name"
  dirname "$file" | cut -c3- >>"$folder/$name.used-by"
done
cd "$OLDPWD"

{
  echo "provefinch contains these libraries."
  for used in "$folder"/*.used-by; do
    printf '\n%s\n%s\n\n' "$(printf '=%.0s' {1..80})" "$(sort -u "$used" | paste -sd ' ' -)"
    cat "${used%.used-by}"
  done
} >LICENSE-THIRD-PARTY.txt

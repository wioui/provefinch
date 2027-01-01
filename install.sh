#!/bin/sh
# Install provefinch from its latest GitHub release. No Rust, no login, no token.
#
#   curl -fsSL https://raw.githubusercontent.com/wioui/provefinch/main/install.sh | sh
#
# It downloads the program for this system from
# https://github.com/wioui/provefinch/releases, checks it against the SHA-256 file of the same
# release, and puts it in ~/.local/bin, or in the folder $PROVEFINCH_BIN.
#
#   PROVEFINCH_BIN=/usr/local/bin   where to put it
#   PROVEFINCH_VERSION=0.1.2        a release other than the latest
#
# Test only: PROVEFINCH_BASE=file:///path/to/dist reads the release files from a local folder
# instead of GitHub. It is for testing the archive layout and SHA-256 check without a release.
#
# The whole script is one function that runs on the last line: a download that stops half way
# runs nothing.

set -eu

REPO="wioui/provefinch"

say() {
  printf '%s\n' "$*"
}

fail() {
  printf 'install.sh: %s\n' "$*" >&2
  exit 1
}

# The first of these programs that exists.
first_of() {
  for name in "$@"; do
    if command -v "$name" >/dev/null 2>&1; then
      printf '%s' "$name"
      return 0
    fi
  done
  return 1
}

# The system, as the names of the release files write it.
target_of() {
  system=$(uname -s)
  machine=$(uname -m)
  case "$machine" in
    x86_64 | amd64) machine=x86_64 ;;
    aarch64 | arm64) machine=aarch64 ;;
    *) fail "no program for the processor $machine" ;;
  esac
  case "$system" in
    Linux) printf '%s-unknown-linux-musl' "$machine" ;;
    Darwin)
      # A shell that runs under Rosetta says x86_64 on a Mac with an Apple chip.
      if [ "$machine" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || true)" = 1 ]; then
        machine=aarch64
      fi
      printf '%s-apple-darwin' "$machine"
      ;;
    *) fail "no program for $system: on Windows, use WSL" ;;
  esac
}

# Download $1 to the file $2. HTTPS only, except for the test-only file:// base.
download() {
  case "$1" in
    file://*)
      cp "${1#file://}" "$2" || fail "cannot copy $1"
      ;;
    https://*)
      if command -v curl >/dev/null 2>&1; then
        curl --proto '=https' --tlsv1.2 -fsSL -o "$2" "$1" || fail "cannot download $1"
      elif command -v wget >/dev/null 2>&1; then
        wget --https-only -q -O "$2" "$1" || fail "cannot download $1"
      else
        fail "curl or wget is needed"
      fi
      ;;
    *)
      fail "PROVEFINCH_BASE must be an https address or a file:// folder (test only)"
      ;;
  esac
}

# The SHA-256 of the file $1.
hash_of() {
  case $(first_of sha256sum shasum openssl) in
    sha256sum) sha256sum "$1" | cut -d ' ' -f 1 ;;
    shasum) shasum -a 256 "$1" | cut -d ' ' -f 1 ;;
    openssl) openssl dgst -sha256 "$1" | sed 's/^.*= //' ;;
    *) fail "sha256sum, shasum or openssl is needed to check the download" ;;
  esac
}

main() {
  target=$(target_of)
  file="provefinch-$target.tar.gz"
  version=${PROVEFINCH_VERSION:-}
  if [ -n "${PROVEFINCH_BASE:-}" ]; then
    base=${PROVEFINCH_BASE%/}
  elif [ -z "$version" ]; then
    base="https://github.com/$REPO/releases/latest/download"
  else
    version=${version#v}
    case "$version" in
      *[!0-9.]* | "" | .* | *. | *..*) fail "PROVEFINCH_VERSION must look like 0.1.2" ;;
    esac
    base="https://github.com/$REPO/releases/download/v$version"
  fi
  bin=${PROVEFINCH_BIN:-${HOME:?HOME is not set}/.local/bin}

  # Its own folder, empty: nothing that was there can be mistaken for the download.
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT INT TERM

  say "Downloading $file"
  download "$base/$file" "$work/$file"
  download "$base/SHA256SUMS" "$work/SHA256SUMS"

  # A line of the SHA-256 file: the hash, two spaces, the name.
  wanted=$(awk -v name="$file" '$2 == name { print $1 }' "$work/SHA256SUMS")
  [ -n "$wanted" ] || fail "the SHA-256 file of the release does not list $file"
  found=$(hash_of "$work/$file")
  [ "$wanted" = "$found" ] || fail "the download does not match the SHA-256 of the release: nothing installed"
  say "Checked: SHA-256 $found"

  mkdir -p "$work/files"
  tar -xzf "$work/$file" -C "$work/files"
  # The archive holds one top folder named provefinch-<version>-<target>.
  top=
  for entry in "$work/files"/*; do
    [ -d "$entry" ] || fail "the archive does not hold one top folder"
    [ -z "$top" ] || fail "the archive holds more than one top folder"
    top=$entry
  done
  [ -n "$top" ] && [ -f "$top/provefinch" ] || fail "the archive does not hold the program"

  mkdir -p "$bin" || fail "cannot create $bin: give another folder with PROVEFINCH_BIN"
  # Copied beside its place, then renamed: a program that runs is never half written.
  cp "$top/provefinch" "$bin/.provefinch.new" || fail "cannot write in $bin: give another folder with PROVEFINCH_BIN"
  chmod 755 "$bin/.provefinch.new"
  mv -f "$bin/.provefinch.new" "$bin/provefinch"

  say "Installed: $("$bin/provefinch" --version 2>/dev/null || printf 'provefinch') in $bin"
  case ":${PATH:-}:" in
    *":$bin:"*) ;;
    *) say "Add $bin to your PATH to run it by name." ;;
  esac
  say "Try it: provefinch --help"
}

main "$@"

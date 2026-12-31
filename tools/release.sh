#!/usr/bin/env bash
# Build and publish a provefinch release from the owner's Mac.
#
#   tools/release.sh build [--local] vX.Y.Z
#   tools/release.sh publish vX.Y.Z
#
# build clones the commit into a fresh folder and builds the four targets in parallel.
# --local builds the local HEAD and marks the folder "not for publication".
# publish is for the owner: it pushes the tag, makes a draft release, asks, then publishes.

set -euo pipefail

REPO="wioui/provefinch"
RUST="1.101.0"
LINUX_IMAGE="rust:1.101.0-bookworm@sha256:2c873f08f668851095c2df73442a1a3097ba696d5a3ad46b05b52b69cf6b2e19"
TARGETS=(aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-musl x86_64-unknown-linux-musl)
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$SCRIPT_DIR/.." && pwd)
TMP_ROOT=${TMPDIR:-/tmp}
TMP_ROOT=${TMP_ROOT%/}

export PATH="$HOME/.cargo/bin:$PATH"
export RUSTUP_TOOLCHAIN="$RUST"

fail() {
  printf 'release.sh: %s\n' "$*" >&2
  exit 1
}

say() {
  printf '%s\n' "$*"
}

usage() {
  cat <<'EOF'
Usage:
  tools/release.sh build [--local] vX.Y.Z
  tools/release.sh publish vX.Y.Z
EOF
}

check_tag() {
  tag=$1
  printf '%s\n' "$tag" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' ||
    fail "tag must look like vX.Y.Z (got '$tag')"
}

cargo_version() {
  sed -n 's/^version = "\(.*\)"$/\1/p' "$1/Cargo.toml" | head -n 1
}

check_tools() {
  command -v docker >/dev/null 2>&1 || fail "docker is needed"
  docker info >/dev/null 2>&1 || fail "Docker is not running"
  arch -x86_64 /usr/bin/true >/dev/null 2>&1 ||
    fail "Rosetta 2 is needed for the x86_64 Mac build; run: softwareupdate --install-rosetta --agree-to-license"
  command -v rustup >/dev/null 2>&1 || fail "rustup is needed"
  command -v gh >/dev/null 2>&1 || fail "gh is needed"
  if ! rustup toolchain list | grep -q "^${RUST}"; then
    fail "Rust $RUST is not installed; run: rustup toolchain install $RUST --profile minimal --target aarch64-apple-darwin --target x86_64-apple-darwin --target aarch64-unknown-linux-musl --target x86_64-unknown-linux-musl"
  fi
  installed=$(rustup target list --toolchain "$RUST" --installed)
  missing=()
  for target in "${TARGETS[@]}"; do
    printf '%s\n' "$installed" | grep -qx "$target" || missing+=("$target")
  done
  if [ ${#missing[@]} -gt 0 ]; then
    fail "Rust target(s) missing; run: rustup target add --toolchain $RUST ${missing[*]}"
  fi
  actual=$(rustc --version | awk '{print $2}')
  [ "$actual" = "$RUST" ] || fail "expected rustc $RUST but found $actual; check that $HOME/.cargo/bin is first in PATH"
}

check_ci() {
  commit=$1
  run_id=$(gh run list --repo "$REPO" --commit "$commit" --workflow ci.yml --limit 20 \
    --json databaseId,status,conclusion \
    --jq '.[] | select(.status == "completed" and .conclusion == "success") | .databaseId' |
    head -n 1 || true)
  [ -n "$run_id" ] || fail "CI has not succeeded on $commit; push main and wait for CI first"
  jobs=$(gh run view "$run_id" --repo "$REPO" --json jobs \
    --jq '.jobs[] | select(.name | test("macos"; "i") | not) | "\(.name)\t\(.conclusion)"')
  [ -n "$jobs" ] || fail "CI run $run_id has no jobs other than macOS"
  while IFS=$'\t' read -r name conclusion; do
    [ "$conclusion" = "success" ] || fail "CI job '$name' on $commit has conclusion '$conclusion'"
  done <<<"$jobs"
}

build_builder_images() {
  for spec in "linux/arm64 arm64" "linux/amd64 amd64"; do
    platform=${spec%% *}
    suffix=${spec##* }
    image="provefinch-builder:$RUST-$suffix"
    say "Building Linux builder image for $platform..."
    if ! docker build --platform "$platform" -t "$image" \
      -f "$work/repo/tools/Dockerfile" "$work/repo/tools" \
      >"$work/logs/image-$suffix.log" 2>&1; then
      tail -n 40 "$work/logs/image-$suffix.log" >&2 || true
      fail "docker build failed for $platform (see $work/logs/image-$suffix.log)"
    fi
  done
}

build_target() {
  target=$1
  clone="$work/src-$target"
  started=$(date +%s)
  case "$target" in
    aarch64-apple-darwin)
      export MACOSX_DEPLOYMENT_TARGET=11.0
      cd "$clone"
      cargo test --locked --target "$target"
      tools/package.sh "$target"
      ;;
    x86_64-apple-darwin)
      export MACOSX_DEPLOYMENT_TARGET=10.12
      export CARGO_TARGET_X86_64_APPLE_DARWIN_RUNNER="arch -x86_64"
      cd "$clone"
      cargo test --locked --target "$target"
      tools/package.sh "$target"
      ;;
    aarch64-unknown-linux-musl)
      docker run --rm --platform linux/arm64 \
        -v "$clone:/src" -w /src \
        -v "provefinch-cargo-registry-$target:/usr/local/cargo/registry" \
        "provefinch-builder:$RUST-arm64" \
        bash -c "cargo test --locked --target $target && tools/package.sh $target"
      ;;
    x86_64-unknown-linux-musl)
      docker run --rm --platform linux/amd64 \
        -v "$clone:/src" -w /src \
        -v "provefinch-cargo-registry-$target:/usr/local/cargo/registry" \
        "provefinch-builder:$RUST-amd64" \
        bash -c "cargo test --locked --target $target && tools/package.sh $target"
      ;;
  esac
  echo $(( $(date +%s) - started )) >"$work/logs/$target.time"
}

cmd_build() {
  local_mode=0
  tag=
  for arg in "$@"; do
    case "$arg" in
      --local) local_mode=1 ;;
      -*) fail "unknown option $arg" ;;
      *)
        [ -z "$tag" ] || fail "only one tag is allowed"
        tag=$arg
        ;;
    esac
  done
  [ -n "$tag" ] || {
    usage
    fail "missing tag"
  }
  check_tag "$tag"
  version=${tag#v}
  check_tools

  if [ "$local_mode" -eq 1 ]; then
    commit=$(git -C "$ROOT" rev-parse HEAD)
    if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
      say "Notice: the working copy has uncommitted changes; --local builds HEAD $commit only."
    fi
  else
    remote=$(git ls-remote "https://github.com/$REPO.git" \
      "refs/tags/$tag" "refs/tags/$tag^{}" "refs/heads/main" || true)
    peeled=$(printf '%s\n' "$remote" | awk -v ref="refs/tags/$tag^{}" '$2 == ref {print $1; exit}')
    direct=$(printf '%s\n' "$remote" | awk -v ref="refs/tags/$tag" '$2 == ref {print $1; exit}')
    main_sha=$(printf '%s\n' "$remote" | awk '$2 == "refs/heads/main" {print $1; exit}')
    if [ -n "$peeled" ] || [ -n "$direct" ]; then
      commit=${peeled:-$direct}
    else
      commit=$main_sha
    fi
    [ -n "$commit" ] || fail "cannot find $tag or main on https://github.com/$REPO.git"
  fi

  work="$TMP_ROOT/provefinch-release-$tag"
  [ ! -e "$work" ] || fail "$work already exists; move it away first"
  mkdir -p "$work/logs"
  overall_start=$(date +%s)

  say "Cloning $commit..."
  if [ "$local_mode" -eq 1 ]; then
    git clone --quiet --no-local "$ROOT" "$work/repo"
  else
    git clone --quiet "https://github.com/$REPO.git" "$work/repo"
  fi
  git -C "$work/repo" checkout --quiet --detach "$commit"
  actual_commit=$(git -C "$work/repo" rev-parse HEAD)
  [ "$actual_commit" = "$commit" ] || fail "clone is at $actual_commit, expected $commit"
  found_version=$(cargo_version "$work/repo")
  [ "$found_version" = "$version" ] ||
    fail "Cargo.toml has version '$found_version', expected '$version' for $tag"
  if [ "$local_mode" -eq 0 ]; then
    check_ci "$commit"
  fi

  for target in "${TARGETS[@]}"; do
    git clone --quiet "$work/repo" "$work/src-$target"
    git -C "$work/src-$target" checkout --quiet --detach "$commit"
  done

  build_builder_images

  pids=()
  for target in "${TARGETS[@]}"; do
    ( build_target "$target" ) >"$work/logs/$target.log" 2>&1 &
    pids+=("$!")
  done
  failed=0
  for i in "${!TARGETS[@]}"; do
    target=${TARGETS[$i]}
    if ! wait "${pids[$i]}"; then
      failed=1
      say "FAILED: $target (last lines of $work/logs/$target.log):" >&2
      tail -n 40 "$work/logs/$target.log" >&2 || true
    fi
  done
  [ "$failed" -eq 0 ] || fail "one or more targets failed; logs are in $work/logs"

  mkdir -p "$work/dist"
  for target in "${TARGETS[@]}"; do
    archive="$work/src-$target/dist/provefinch-$target.tar.gz"
    [ -f "$archive" ] || fail "missing $archive"
    cp "$archive" "$work/dist/"
  done
  (cd "$work/dist" && shasum -a 256 provefinch-*.tar.gz >SHA256SUMS)
  file_count=$(find "$work/dist" -mindepth 1 -maxdepth 1 -type f | wc -l | tr -d ' ')
  [ "$file_count" -eq 5 ] || fail "dist should hold 4 archives and SHA256SUMS"

  for target in "${TARGETS[@]}"; do
    check_dir="$work/check/$target"
    rm -rf "$check_dir"
    mkdir -p "$check_dir"
    tar -xzf "$work/dist/provefinch-$target.tar.gz" -C "$check_dir"
    top="$check_dir/provefinch-$version-$target"
    [ -d "$top" ] || fail "archive for $target has no top folder provefinch-$version-$target"
    [ -x "$top/provefinch" ] || fail "archive for $target does not hold provefinch"
    [ -f "$top/LICENSE" ] || fail "archive for $target does not hold LICENSE"
    [ -f "$top/LICENSE-THIRD-PARTY.txt" ] || fail "archive for $target does not hold LICENSE-THIRD-PARTY.txt"
    entries=$(find "$top" -mindepth 1 -maxdepth 1 | wc -l | tr -d ' ')
    [ "$entries" -eq 3 ] || fail "archive for $target holds unexpected files"
    case "$target" in
      aarch64-apple-darwin)
        got=$("$top/provefinch" --version)
        ;;
      x86_64-apple-darwin)
        got=$(arch -x86_64 "$top/provefinch" --version)
        ;;
      aarch64-unknown-linux-musl)
        got=$(docker run --rm --platform linux/arm64 -v "$top:/check:ro" \
          "provefinch-builder:$RUST-arm64" /check/provefinch --version)
        ;;
      x86_64-unknown-linux-musl)
        got=$(docker run --rm --platform linux/amd64 -v "$top:/check:ro" \
          "provefinch-builder:$RUST-amd64" /check/provefinch --version)
        ;;
    esac
    [ "$got" = "provefinch $version" ] ||
      fail "$target --version printed '$got', expected 'provefinch $version'"
    say "Checked: $target prints $got"
  done

  if [ "$local_mode" -eq 1 ]; then local_flag=1; else local_flag=0; fi
  {
    printf 'tag=%s\n' "$tag"
    printf 'version=%s\n' "$version"
    printf 'commit=%s\n' "$commit"
    printf 'toolchain=%s\n' "$RUST"
    printf 'image=%s\n' "$LINUX_IMAGE"
    printf 'date=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    printf 'local=%s\n' "$local_flag"
  } >"$work/BUILD-INFO"

  say ""
  for target in "${TARGETS[@]}"; do
    if [ -f "$work/logs/$target.time" ]; then
      say "Build time $target: $(cat "$work/logs/$target.time")s"
    fi
  done
  say "Total build time: $(( $(date +%s) - overall_start ))s"
  say ""
  if [ "$local_mode" -eq 1 ]; then
    say "Warning: --local build, not for publication (built from local HEAD $commit)."
  fi
  say "Release folder: $work"
  say "Commit: $commit"
  say "Archives and checksums are in $work/dist:"
  ls -lh "$work/dist" | sed 's/^/  /'
}

cmd_publish() {
  [ $# -eq 1 ] || {
    usage
    fail "publish takes one tag"
  }
  [ "$1" != "--local" ] || fail "publish refuses --local"
  tag=$1
  check_tag "$tag"
  version=${tag#v}
  work="$TMP_ROOT/provefinch-release-$tag"
  [ -d "$work/dist" ] || fail "no build folder at $work; run tools/release.sh build $tag first"
  [ -f "$work/BUILD-INFO" ] || fail "no BUILD-INFO at $work; run tools/release.sh build $tag first"
  grep -qx 'local=0' "$work/BUILD-INFO" || fail "publish refuses a --local build; build $tag from origin/main first"
  grep -qx "version=$version" "$work/BUILD-INFO" || fail "BUILD-INFO is not for version $version"
  (cd "$work/dist" && shasum -a 256 -c SHA256SUMS) || fail "SHA256SUMS does not match dist"
  commit=$(sed -n 's/^commit=//p' "$work/BUILD-INFO")
  [ -n "$commit" ] || fail "BUILD-INFO has no commit"

  if git -C "$ROOT" rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    tagged=$(git -C "$ROOT" rev-parse "$tag^{commit}")
    [ "$tagged" = "$commit" ] || fail "tag $tag points to $tagged, not $commit"
  else
    git -C "$ROOT" tag "$tag" "$commit"
  fi
  git -C "$ROOT" push origin "refs/tags/$tag"

  gh release create "$tag" "$work/dist"/* --repo "$REPO" --draft --verify-tag \
    --title "provefinch $version" \
    --notes "What changed: https://github.com/$REPO/blob/$tag/CHANGELOG.md"
  say "Draft release $tag:"
  gh release view "$tag" --repo "$REPO" --json assets --jq '.assets[] | "  \(.name) \(.size)"'
  say "Local files in $work/dist:"
  ls -l "$work/dist" | sed 's/^/  /'
  printf 'Publish %s? [y/N] ' "$tag"
  read -r answer || answer=
  case "$answer" in
    y | Y) ;;
    *)
      say "Stopped; draft release $tag left unpublished."
      exit 0
      ;;
  esac

  gh release edit "$tag" --repo "$REPO" --draft=false
  say "Published $tag; waiting for the release attestation..."
  deadline=$(( $(date +%s) + 180 ))
  until gh release verify "$tag" --repo "$REPO" >/dev/null 2>&1; do
    if [ "$(date +%s)" -ge "$deadline" ]; then
      fail "release $tag is not verified yet; run: gh release verify $tag --repo $REPO"
    fi
    sleep 5
  done
  for file in "$work/dist"/*; do
    [ -f "$file" ] || continue
    gh release verify-asset "$tag" "$file" --repo "$REPO"
  done
  say "Verified $tag."
}

case "${1:-}" in
  build)
    shift
    cmd_build "$@"
    ;;
  publish)
    shift
    cmd_publish "$@"
    ;;
  *)
    usage
    exit 1
    ;;
esac

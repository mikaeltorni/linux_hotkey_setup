#!/usr/bin/env bash
# build_lhs_tools.sh — Build the lhs-tools Rust binary for installers and CI.
#
# Preference order:
#   1. Local cargo/rustc (PATH or ~/.cargo/bin) — always run incremental
#      `cargo build --release --locked` then install into dist/lhs-tools.
#   2. Existing fresh dist/lhs-tools only when cargo is unavailable and sources
#      are not newer than the binary (offline / no-toolchain fallback).
#   3. Docker/Podman rust:1.99.1-bookworm image when cargo is missing.
#
# Usage:
#   bash scripts/build_lhs_tools.sh           # build into dist/lhs-tools
#   bash scripts/build_lhs_tools.sh --print   # print path to binary (build if needed)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DIST_DIR="$REPO_ROOT/dist"
DIST_BIN="$DIST_DIR/lhs-tools"
TARGET_BIN="$REPO_ROOT/target/release/lhs-tools"
PRINT_ONLY=0
RUST_IMAGE="${HKS_RUST_IMAGE:-rust:1.99.1-bookworm}"

log() { printf '[build_lhs_tools] %s\n' "$*" >&2; }

# shellcheck source=../.installer-support/rust_build_helpers.sh
source "$REPO_ROOT/.installer-support/rust_build_helpers.sh"

usage() {
  cat >&2 <<'EOF'
Usage: bash scripts/build_lhs_tools.sh [--print]

Build the lhs-tools release binary into dist/lhs-tools.
With --print, also write the absolute binary path to stdout.
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --print) PRINT_ONLY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) log "Unknown argument: $1"; usage; exit 1 ;;
  esac
done

# Build and install using local Cargo.
# Parameters: none.
# Returns: zero on success or a nonzero failure status.
build_with_cargo() {
  printf '%s\n' "build_with_cargo: parameters=none" >&2
  log "Building with local cargo…"
  (
    cd "$REPO_ROOT"
    cargo build --release --locked --bin lhs-tools
    mkdir -p "$DIST_DIR"
    install -m 0755 "${CARGO_TARGET_DIR:-target}/release/lhs-tools" "$DIST_BIN"
  )
  local status=$?
  printf 'build_with_cargo: status=%s\n' "$status" >&2
  return "$status"
}

# Build and install using a container.
# Parameters: none.
# Returns: zero on success or a nonzero failure status.
build_with_container() {
  printf '%s\n' "build_with_container: parameters=none" >&2
  local engine
  engine="$(container_engine)" || {
    log "Neither docker nor podman is available for containerized build."
    return 1
  }
  log "Building with $engine ($RUST_IMAGE)…"
  mkdir -p "$DIST_DIR" "$REPO_ROOT/target"
  "$engine" run --rm \
    --user "$(id -u):$(id -g)" \
    -e CARGO_HOME=/src/.cargo-container \
    -e CARGO_TARGET_DIR=/src/target \
    -v "$REPO_ROOT:/src:rw" \
    -w /src \
    "$RUST_IMAGE" \
    cargo build --release --locked --bin lhs-tools
  install -m 0755 "$TARGET_BIN" "$DIST_BIN"
  local status=$?
  printf 'build_with_container: status=%s\n' "$status" >&2
  return "$status"
}

# Select a build route and optionally print the resulting path.
# Parameters: none.
# Returns: zero on success or a nonzero failure status.
main() {
  printf '%s\n' "main: parameters=none" >&2
  if ensure_cargo_on_path; then
    build_with_cargo
  elif dist_is_fresh; then
    log "Using existing $DIST_BIN (cargo unavailable; sources not newer)"
  elif build_with_container; then
    :
  elif have_binary "$TARGET_BIN"; then
    if find "$REPO_ROOT/src" "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" \
         -type f -newer "$TARGET_BIN" 2>/dev/null | head -1 | grep -q .; then
      log "Cannot promote stale $TARGET_BIN (sources are newer; install cargo or docker/podman)."
      exit 1
    fi
    log "WARNING: promoting existing $TARGET_BIN without rebuild (no cargo/container)"
    mkdir -p "$DIST_DIR"
    install -m 0755 "$TARGET_BIN" "$DIST_BIN"
  else
    log "Cannot build lhs-tools: install cargo (rustup or apt install cargo) or docker/podman."
    exit 1
  fi

  if ! have_binary "$DIST_BIN"; then
    log "Build finished but $DIST_BIN is missing or not executable."
    exit 1
  fi

  reclaim_build_artifacts_for_invoker || exit 1

  if [ "$PRINT_ONLY" -eq 1 ]; then
    printf '%s\n' "$DIST_BIN"
  else
    log "Ready: $DIST_BIN"
  fi
  local status=$?
  printf 'main: status=%s\n' "$status" >&2
  return "$status"
}

main "$@"

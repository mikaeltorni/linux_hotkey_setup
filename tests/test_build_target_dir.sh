#!/usr/bin/env bash
# Verify local builds promote the executable from Cargo's configured directory.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf -- "$fixture"' EXIT
mkdir -p "$fixture/repo/scripts" "$fixture/bin"
cp "$root/scripts/build_lhs_tools.sh" "$fixture/repo/scripts/"
mkdir -p "$fixture/repo/.installer-support"
cp "$root/.installer-support/rust_build_helpers.sh" "$fixture/repo/.installer-support/"
cat > "$fixture/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
set -euo pipefail
target="${CARGO_TARGET_DIR:-target}"
mkdir -p "$target/release"
printf '#!/bin/sh\nexit 0\n' > "$target/release/lhs-tools"
chmod +x "$target/release/lhs-tools"
CARGO
chmod +x "$fixture/bin/cargo"

for target in "$fixture/external target" 'relative target' target; do
  rm -f -- "$fixture/repo/dist/lhs-tools"
  result="$(HOME="$fixture" PATH="$fixture/bin:$PATH" CARGO_TARGET_DIR="$target" \
    bash "$fixture/repo/scripts/build_lhs_tools.sh" --print)"
  test "$result" = "$fixture/repo/dist/lhs-tools"
  test -x "$result"
done
printf '%s\n' 'PASS: hotkey setup build promotes the binary from Cargo target directories'

# Isolate container and offline routes from host Cargo and container engines.
repo="$fixture/repo"
mkdir -p "$repo/src" "$repo/target/release"
touch "$repo/Cargo.toml" "$repo/Cargo.lock"
rm "$fixture/bin/cargo"
for tool in bash dirname mkdir id install find grep head mktemp mv rm; do
  ln -s "$(command -v "$tool")" "$fixture/bin/$tool"
done
cat > "$fixture/bin/docker" <<'DOCKER'
#!/bin/bash
[[ "$*" == *"cargo build --release --locked --bin lhs-tools" ]] || exit 2
[[ "$MODE" != failed* ]] || exit 42
printf 'built\n' > "$HOME/repo/target/release/lhs-tools"
DOCKER
chmod +x "$fixture/bin/docker"
target="$repo/target/release/lhs-tools"
dist="$repo/dist/lhs-tools"
for mode in failed failed-fresh install-error success offline-stale offline-fresh; do
  printf 'old\n' > "$dist"
  printf 'cached\n' > "$target"
  chmod +x "$dist" "$target"
  touch -d '2000-01-01' "$dist" "$target"
  case "$mode" in
    install-error)
      mv "$fixture/bin/install" "$fixture/bin/real-install"
      printf '#!/bin/bash\nprintf partial > "${!#}"\nexit 1\n' > "$fixture/bin/install"
      chmod +x "$fixture/bin/install" ;;
    success) mv -Tf "$fixture/bin/real-install" "$fixture/bin/install" ;;
    offline-stale) rm "$fixture/bin/docker" ;;
    failed-fresh|offline-fresh) touch "$target" ;;
  esac
  status=0
  result="$(HOME="$fixture" PATH="$fixture/bin" MODE="$mode" bash "$repo/scripts/build_lhs_tools.sh" --print)" || status=$?
  case "$mode" in
    success) [[ $status == 0 && $result == "$dist" && -x "$dist" && $(<"$dist") == built ]] ;;
    offline-fresh) [[ $status == 0 && $result == "$dist" && $(<"$dist") == cached ]] ;;
    *) [[ $status != 0 && -z $result && $(<"$dist") == old ]] ;;
  esac || { echo "Failed build case: $mode" >&2; exit 1; }
done

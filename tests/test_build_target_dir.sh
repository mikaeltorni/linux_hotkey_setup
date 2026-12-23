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

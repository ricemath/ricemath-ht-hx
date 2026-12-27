#!/usr/bin/env bash
# Build the pyrmathhthx source package with no licence copies in python/.
# The root crate (the path dependency) brings LICENSE-MIT, LICENSE-APACHE and NOTICE into the
# archive, one time each, at its root. Copies in python/ would make maturin add the file twice.
# Usage: tools/python/build_sdist.sh OUT   (MATURIN="python -m maturin" overrides the command)
set -euo pipefail

usage() { printf 'usage: %s OUT\n' "$0" >&2; exit 2; }
[ "$#" -eq 1 ] || usage

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
PY="$ROOT/python"
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"

ASIDE="$(mktemp -d)"
MOVED=()
restore() {
  local name
  for name in ${MOVED[@]+"${MOVED[@]}"}; do
    mv -f "$ASIDE/$name" "$PY/$name"
  done
  rmdir "$ASIDE" 2>/dev/null || true
}
trap restore EXIT

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$PY/$name" ]; then
    mv "$PY/$name" "$ASIDE/$name"
    MOVED+=("$name")
  fi
done

cd "$PY"
PYTHONDONTWRITEBYTECODE=1 ${MATURIN:-maturin} sdist --out "$OUT"

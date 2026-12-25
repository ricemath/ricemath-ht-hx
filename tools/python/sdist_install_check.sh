#!/usr/bin/env bash
# Install the pyrmathhthx source package with no built C library, then run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
SRC_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
REPO=$(cd "$(dirname "$0")/../.." && pwd)
[ -s "$RESULTS" ] || { echo "sdist check: no results file $RESULTS" >&2; exit 1; }
shopt -s nullglob
ARCHIVES=("$SRC_DIR"/pyrmathhthx-*.tar.gz)
[ "${#ARCHIVES[@]}" -eq 1 ] || { echo "sdist check: expected one pyrmathhthx-*.tar.gz in $SRC_DIR" >&2; exit 1; }

WORK=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
unset RICEMATH_HT_HX_LIB RICEMATH_HT_HX_PYO3 PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$WORK/venv"
PY="$WORK/venv/bin/python"
[ -x "$PY" ] || PY="$WORK/venv/Scripts/python.exe"
if "$PY" -c 'import maturin' 2>/dev/null; then
  "$PY" -m pip install --quiet --no-deps --no-build-isolation "${ARCHIVES[0]}"
else
  mkdir "$WORK/unpacked"
  tar -xzf "${ARCHIVES[0]}" -C "$WORK/unpacked"
  (cd "$WORK/unpacked"/pyrmathhthx-* && maturin build --release --offline --out "$WORK/wheels")
  "$PY" -m pip install --quiet --no-deps --no-index --find-links "$WORK/wheels" pyrmathhthx
fi

mkdir "$WORK/run"
cd "$WORK/run"
export RICEMATH_HT_HX_RESULTS="$RESULTS"
"$PY" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathhthx")
root = pathlib.Path(spec.origin).parent
if (root / "_lib").exists():
    sys.exit("sdist check: _lib/ exists in the install")
import pyrmathhthx
from pyrmathhthx import _native

lib = _native.load()
module = pathlib.Path(sys.modules["pyrmathhthx._native_pyo3"].__file__).resolve()
assert pathlib.Path(lib._name).resolve() == module, (lib._name, module)
PY
"$PY" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir . "$REPO/python/tests/test_replay.py"

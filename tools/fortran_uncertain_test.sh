#!/usr/bin/env bash
# Builds the Fortran binding in a scratch copy and runs the uncertain tests (needs gfortran, fpm).
# Run from the repository root after: cargo build --release -p ricemath-ht-hx-capi
set -euo pipefail
ROOT=$PWD
mkdir -p target/fortran/lib
cp target/release/libricemath_ht_hx_capi.a target/fortran/lib/
DIR=$(mktemp -d "$ROOT/target/fortran/uncertain.XXXXXX")
cp -r fortran/fpm.toml fortran/src fortran/test fortran/example "$DIR/"
cd "$DIR"
export RICEMATH_HT_HX_UNCERTAIN_REFERENCE="$ROOT/tests/data/uncertain_reference.tsv"
fpm test "${@:-test_uncertain_reference}" \
  --flag "-std=f2018 -Wall -Wextra -Werror -fimplicit-none -fcheck=all" \
  --link-flag "-L$ROOT/target/fortran/lib"

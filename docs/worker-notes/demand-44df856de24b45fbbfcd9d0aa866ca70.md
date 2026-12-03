Deconflict: base dev-001 already adds the same C-API functions (p_and_r, series_*, temperatures_at, ntu, size_ua) with a double[2] pair output.
The branch added them again with an RmHxPair struct (same memory layout), which duplicated definitions in lib.rs and header.
Took the dev-001 version of capi/tests/smoke.c, tools/gen_capi.py, capi/src/lib.rs, capi/include/ricemath_hx.h and docs/c-api.md.
Perl FFI keeps its Pair records; the layout is the same, so it works with either form.
gen_capi.py --check passes. No conflict markers remain.

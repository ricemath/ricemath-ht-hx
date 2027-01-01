step "Independent verification: source audits and 100-point binding comparisons"
python3 -I tools/sverif/gen_go_audit.py --check
python3 -I tools/sverif/audit_sources.py --check
python3 -I tools/sverif/check_grids.py
RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" python3 -I tools/sverif/cross_surface.py

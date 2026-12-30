step "Basics: the check tool finds its faults, then checks the repository"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-ht-hx-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_ht_hx_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_ht_hx_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_ht_hx_capi > "$basics_tmp/flags"
# shellcheck disable=SC2046
cc -std=c99 $(cat "$basics_tmp/flags") capi/tests/smoke.c -o "$basics_tmp/smoke"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/smoke"

step "Independent verification: C argument detail and C oracle replay"
python3 -I tools/sverif/gen_c_audit.py --check
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/sverif.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/sverif
target/capi/sverif

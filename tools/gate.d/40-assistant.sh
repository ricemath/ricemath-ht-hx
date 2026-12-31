step "Assistant: descriptions, examples and word search for each function"
PYTHONPATH=python RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" python3 tools/check_assistant.py pyrmathhthx --self-test
PYTHONPATH=python RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" python3 tools/check_assistant.py pyrmathhthx

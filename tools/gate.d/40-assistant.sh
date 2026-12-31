step "Assistant: descriptions, examples and word search for each function"
PYTHONPATH=python RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" python3 tools/check_assistant.py pyrmathhthx --self-test
PYTHONPATH=python RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" python3 tools/check_assistant.py pyrmathhthx
# Check the installed wheel with the same resource test as the source package.
(
    unset PYTHONPATH RICEMATH_HT_HX_LIB RICEMATH_HT_HX_PYO3
    cd target/wheel-test
    "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
        --import-mode=importlib --rootdir . \
        "$OLDPWD/python/tests/test_assistant.py"
)

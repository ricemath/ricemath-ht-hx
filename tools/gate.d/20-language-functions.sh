step "Languages: each language has the functions of the C header, or a reason"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_ht_hx_capi.so

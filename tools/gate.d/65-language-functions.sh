# Each language has each function of the C header; the library exports the names of the header.
step "Languages: functions of the C header in each language folder"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_gum_capi.so

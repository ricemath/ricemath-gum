# Each language has each function of the C header. The --exports step is in tools/gate.sh, after the C library build.
step "Languages: functions of the C header in each language folder"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

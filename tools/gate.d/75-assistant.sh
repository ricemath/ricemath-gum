# Assistant examples and search use the same C library path as the Python package tests.
step "Assistant: examples, search, self-test and installed wheel resource"
nice -n 10 cargo build --offline --locked -j 2 --quiet --release -p ricemath-gum-capi
export PYTHONPATH="$PWD/python"
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_GUM_LIB="$PWD/target/release/libricemath_gum_capi.so"
python3 tools/check_assistant.py pyrmathgum --self-test
python3 tools/check_assistant.py pyrmathgum
ruff check --config tools/lint/ruff.toml tools/check_assistant.py python/tests/test_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py python/tests/test_assistant.py
python3 -I tools/python/stage_lib.py
mkdir -p target/assistant-wheels
(
    cd python
    nice -n 10 maturin build --quiet --release --locked --offline --compatibility linux -j 2 \
        --target-dir "$OLDPWD/target/pyo3" --out "$OLDPWD/target/assistant-wheels"
)
python3 -m venv --system-site-packages target/assistant-venv
target/assistant-venv/bin/python -m pip install --no-index --no-deps --force-reinstall \
    target/assistant-wheels/pyrmathgum-*.whl
(
    unset PYTHONPATH RICEMATH_GUM_LIB RICEMATH_GUM_PYO3_DIR
    target/assistant-venv/bin/python -I python/tests/test_assistant.py
)

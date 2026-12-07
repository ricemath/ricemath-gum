# Worker notes: GUM-PYTHON-PYO3-PYRMGUM-3, post-check fix

Plan: fix the pyright finding at python/tests/test_replay.py:342 ("not a valid exception class").
Cause: the error-class tuple was typed `tuple[type, ...]`, so the `except` union was not an exception type.
Fix: type it `tuple[type[g.GumError], ...]` in backend_table and compare_call, and the set as `set[type[g.GumError]]`.
- ruff check and ruff format --check with tools/lint/ruff.toml on python/: pass.
- Next: run tools/gate.sh to confirm GATE GREEN.
- 2026-12-07T23:00:46Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T23:01:46Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T23:02:46Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T23:03:47Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T23:04:47Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.

# Worker notes demand-f19c5ebfe15a480eaef3daeb4e218add

Task GUM-PYTHON-PYO3-PYRMGUM-3: replay through pyo3 backend, maturin pyproject, wheels.yml via maturin-action, gate wheel step, docs/python.md.
Plan: read AGENTS.md/PLAN.md, inspect python/ layout and gate wheel step, then edit pyproject, tests, gate, workflow, docs.
Run gate at end; commit often.
- turn 10: maturin is a CLI only (no python module); gate wheel step will call maturin build; removed setup.py; C lib staged to python/pyrmgum/_lib (ignored)
- turn 16: pyproject (maturin), gate wheel step, replay parametrized ctypes/pyo3, wheels.yml via maturin-action written; next docs + config tests, then gate
- turn 20: ruff clean; running tools/gate.sh in background
- turn 22: gate failed on noqa ban (check_lints); removed noqa, rerunning gate
- turn 24: S603 not allowed; stage_lib now copy-only, cargo build runs before it; rerun gate
- 2026-12-07T22:39:44Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T22:40:44Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T22:41:45Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T22:42:45Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T22:43:46Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.
- 2026-12-07T22:44:46Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-f19c5ebfe15a480eaef3daeb4e218add.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh, tools/python/stage_lib.py.

# Worker notes: GUM-PYTHON-PYO3-PYRMGUM-3, post-check fix

Plan: fix the pyright finding at python/tests/test_replay.py:342 ("not a valid exception class").
Cause: the error-class tuple was typed `tuple[type, ...]`, so the `except` union was not an exception type.
Fix: type it `tuple[type[g.GumError], ...]` in backend_table and compare_call, and the set as `set[type[g.GumError]]`.
- ruff check and ruff format --check with tools/lint/ruff.toml on python/: pass.
- Next: run tools/gate.sh to confirm GATE GREEN.

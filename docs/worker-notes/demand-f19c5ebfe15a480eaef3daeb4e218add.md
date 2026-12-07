# Worker notes demand-f19c5ebfe15a480eaef3daeb4e218add

Fix pyright reportAssignmentType at python/tests/test_replay.py:315 (two GumError classes seen by pyright via different import paths).
Plan: read the lines, type the set loosely or import GumError from the same module path, run pyright + pytest + gate.
- 23:08 set classes typed via cast(type[g.GumError], _errors.GumError); ruff (gate config) green; running pyright + pytest

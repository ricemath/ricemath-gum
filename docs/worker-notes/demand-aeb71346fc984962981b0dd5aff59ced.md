# demand-aeb71346 GUM-PYTHON-PYO3-PYRMGUM-1

Plan: read AGENTS.md, python/pyrmgum/_errors.py, gate.sh; check scope conflict (packet scope lists only two .feature files, but task needs python/pyo3/** and gate.sh).
Then build python/pyo3 crate with exception classes + plain pytest tests, gate step.
- wrote python/pyo3 Cargo.toml + src/lib.rs (classes via type(), partialmethod init, raise_status/raise_error hooks); next: lockfile + build

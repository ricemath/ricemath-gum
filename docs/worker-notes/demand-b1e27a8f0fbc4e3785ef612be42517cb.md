Plan: find plan-row/task-name text in spec/comparison.yaml and src/comparison.rs, rewrite it (comments/citations only).
Add tools/check_user_text.py with self-test, wire a step into tools/gate.sh.
Run only the check's self-test and the affected cargo tests; skip full gate (time limit).
- edits done: spec/comparison.yaml via x2, src/comparison.rs header, tools/check_user_text.py, gate step. Next: cargo test comparison, commit.

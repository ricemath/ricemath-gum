Inspect the existing contributions implementation and task-specific tests.
Fix only authorized contribution files; preserve shared APIs and fixtures.
Verify focused Rust tests, baseline failure, and the configured gate.
Existing implementation, generator, spec, and replays are present. CodeGraph index has no symbols; using direct file reads.
Focused f32/f64 replays pass (2 tests, 0.01 s). Generator ruff check passes; full gate is running.
Existing functions satisfy the requested validation order and scaling. Checking fixture regeneration and the pre-implementation base next.
Fixture regeneration is byte-identical. Removed two redundant generator blank lines to meet the 350-line task limit.

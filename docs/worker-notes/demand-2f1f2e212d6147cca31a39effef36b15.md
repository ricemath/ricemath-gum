Port the normal, sampling, and second-order Rust APIs into the six assigned Go files.
Write fixture replays and property tests first, then preserve Rust validation and arithmetic order.
Use only repository sources and standard-library Go; run focused race tests and the project gate.
The required worker notes are the sole additional path beyond the six task files.
Tests now cover all five fixture functions, both float types, Rust properties, and validation ordering; next verify they fail before adding implementations.
- 2026-12-03T05:07:21Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-2f1f2e212d6147cca31a39effef36b15.md, go/normal_test.go, go/sampling_test.go, go/second_order_test.go.
The test-first run failed on the absent APIs as expected. Implementations now preserve Rust arithmetic and draw order with explicit rounding before sums; next compile and replay.
All six files are implemented and formatted (632 lines); the focused race replay is running for every Rust fixture and property port.

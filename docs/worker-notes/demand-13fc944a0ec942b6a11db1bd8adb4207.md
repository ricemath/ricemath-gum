Read the project plan and existing guide structure before editing.
Add remaining task guides and a question-to-function index within the six-page limit.
Copy every new Rust example into public-API integration tests.
Check repository links, run focused tests, then run the declared gate.
Found five existing guides and two missing groups; added coverage and local-link contract tests before writing pages.
- 2026-12-01T18:35:05Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-13fc944a0ec942b6a11db1bd8adb4207.md, tests/doc_examples.rs.
Confirmed three expected failures for missing guides/index; wrote both remaining guides, all-seven index, and exact executable example copies.
All local links and example execution pass; synchronized rustfmt layouts and added correlation, summary-size, adaptive-capacity and digit-range edge checks.
Edge checks pass; shortened the Monte Carlo output to retain the existing 70-line guide limit after formatting. Running focused tests and full gate next.
Focused suite passes all 16 tests in 0.04 seconds; gate has passed fixture/spec checks, formatting, Clippy and lint checks and is running the existing numerical suite.
Complete: all seven README task groups have guides and indexed question mappings; all links resolve, every Rust example runs, and tools/gate.sh ended GATE GREEN, including no_std host tests and the microcontroller build.

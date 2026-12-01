Implement root API re-exports and deterministic fixture validation report.
Keep changes within the assigned checkout and preserve shared helpers and fixtures.
Use Rust tests to prove exports, all 42 report entries, and deliberate mismatch failure.
Run focused tests and the declared gate; record outcomes for the launcher commit.
The CodeGraph index is empty; its required lookup returned no code. Existing replay closures provide the report adapters; an integration test avoids the example helper lint conflict.
The initial test failed on the missing root exports as required. Exports and all fixture adapters are now written; focused compilation exposed redundant qualifications, which were corrected.
All 42 fixture replays passed; the comparison correctly failed because the report did not exist yet. Generating the deterministic report next; the focused test takes about six seconds.
Generated JSON contains 42 unique function/type entries in the required order. Changing one rows number made report_matches_the_committed_file fail with exit 101; the generated file was restored. Include this negative-check result in the launcher commit message.
Reused the summary field selector for Monte Carlo entries to keep this row below the 400-line limit. The gate has passed fixture, spec, formatting, clippy and lint checks; Rust tests are running.
Complete: the final tools/gate.sh run exited 0 with GATE GREEN, including standard and no_std report replay, all 23 doc tests, clippy, documentation and the microcontroller build. The deliberate mismatch failed with exit 101 and the correct report is restored; no git write was run.

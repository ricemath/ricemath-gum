Implement root API re-exports and deterministic fixture validation report.
Keep changes within the assigned checkout and preserve shared helpers and fixtures.
Use Rust tests to prove exports, all 42 report entries, and deliberate mismatch failure.
Run focused tests and the declared gate; record outcomes for the launcher commit.
The CodeGraph index is empty; its required lookup returned no code. Existing replay closures provide the report adapters; an integration test avoids the example helper lint conflict.
The initial test failed on the missing root exports as required. Exports and all fixture adapters are now written; focused compilation exposed redundant qualifications, which were corrected.
All 42 fixture replays passed; the comparison correctly failed because the report did not exist yet. Generating the deterministic report next; the focused test takes about six seconds.

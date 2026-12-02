Review the existing coverage-shape implementation and the function-budget finding.
Reduce added functions from ten to at most eight without changing behavior.
Keep the task file set intact and verify focused tests plus the project gate.
The graph index is empty; direct inspection found redundant test wrappers and helpers. Combined reference and property checks, removing two functions without changing their assertions.
Focused Rust checks pass. Counting Python too showed ten remaining functions; unified the oracle inverse pair and moved table orchestration into the existing script entry point to reach eight total.
Verified eight added functions across Rust and Python. Regenerated both tables byte-identically; focused tests pass in 0.03 seconds. The first full gate passed; rerunning after the generator refactor.
Complete: eight total added functions, all assertions preserved, regenerated data unchanged, focused tests pass, and the final full gate ends GATE GREEN.

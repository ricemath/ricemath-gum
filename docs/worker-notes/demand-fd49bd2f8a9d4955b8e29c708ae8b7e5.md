Implement trapezoidal coverage factors and probabilities and arcsine coverage factors.
Read the existing numerical contracts and use independent mpmath and scipy oracle values.
Start with failing Rust tests, keep changes within the assigned file set, and run the project gate.
Added test-first replay and property tests; preparing independent oracle tables with fixed G9 bounds.
Generated and independently checked O/X tables before implementation; base test fails on missing APIs. Added all three functions and spec.
Focused tests pass: both independent tables, both float property checks, and shared-reference replay. Fixed generator scalar serialization and lint.
Gate reached Clippy; corrected the required digit separators in one test literal. Rerunning the full gate.
Clippy, all lint checks, and the focused tests pass in the full gate; waiting for remaining std/no_std suites and docs.
Full std suite and doctests passed. The new coverage-shape tests also pass in no_std mode; remaining gate checks continue.
Completed: all three documented APIs, generated f32/f64 O/X tables, property tests, and implemented spec. Full gate ended GATE GREEN, including std, no_std, doctests, lint, and microcontroller build.

Implement the Excel TypeScript package and its four combine functions within the assigned file set.
Write dispatch tests first, then engine/error mapping and strict lint configuration.
Add the required offline Excel gate steps and the single Excel quality rule.
Validate focused tests and the full project gate; record tool availability and timings.
Dispatch tests failed as expected on missing engine.ts; added engine, four functions, and strict package configs. Output covariance uses wrapper return buffer as an Excel column.
Focused Node suite passes (4 tests, 0.115 s); source and test type checks pass. Added all six Excel gate steps; starting the full offline gate.
Excel block reaches GATE GREEN with tsc/eslint simulated absent. Four malformed eslint-disable forms fail with file and line; source restored after each probe.

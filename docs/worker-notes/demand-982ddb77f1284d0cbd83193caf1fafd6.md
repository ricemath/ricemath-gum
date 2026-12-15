Reduce the Ada combine change to the requested line budget.
Read the repository rules and reuse the existing Ada fixture and replay helpers.
Keep the public behavior and coverage while removing repeated code.
Run focused Ada tests and the declared gate before handing in.
The measured change includes the prior dependency helpers; consolidate repeated test adapters and parsing first. Consolidated scalar replay across all forms; retain dependency API and test assertions while reducing matrix parser duplication.
Scalar and matrix replay consolidation retains all fixture rows. Simplified result constructors and shared coefficient validation without changing operation order.
Trimmed unused float-helper carryover to combine needs; matrix fixtures now reuse the scalar O/X/error replay checks. Moved exact and output properties into the generic property suite so both precisions share the same checks; fixture errors replace duplicate scalar error assertions. Reused the common O/X replay for matrix rows and hoisted scalar temporaries to reduce nested blocks. Checking validation order before the full gate. The final size pass removes dependency-only test carryover and keeps all combine fixture and Rust-property coverage.
Focused tests now run after restoring the output finite check after shape validation; the full project gate is running.
Consolidated all combine scenarios in one AUnit fixture and wrote the property matrix by rows. Focused tests and final size check are running.
All six consolidated AUnit scenarios pass, including both precision fixture replays. Removing unused replay statistics gives margin for the required notes within the line budget.
GNAT 14 crashes on a generic reduction expression; restored the explicit max loop. Final verification uses the supported loop form.
Source formatting and whitespace checks pass; the final gate is running with the explicit max loop and unchanged fixture tolerances.
The gate hit a read-only Staticcheck cache; retrying with XDG_CACHE_HOME under target. No project configuration changed.
Rust, C, and Go static checks pass with the writable cache; the gate continues through the language checks.
- 2026-12-15T07:49:04Z launcher: no commit for 61 s; 852 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_gum-combine.adb, ada/src/ricemath_gum-combine.ads, ada/src/ricemath_gum-float_helpers.adb, ada/src/ricemath_gum-float_helpers.ads, ada/tests/combine_tests.adb, ada/tests/combine_tests.ads, ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/run_tests.adb.
Go checks pass. The full gate has reached Perl; Ada fixture and property tests remain green.
Final Ada rebuild and all six consolidated scenarios pass; the complete change is 1,186 added lines before this note.
- 2026-12-15T07:51:36Z launcher: no commit for 60 s; 1004 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_gum-combine.adb, ada/src/ricemath_gum-combine.ads, ada/src/ricemath_gum-float_helpers.adb, ada/src/ricemath_gum-float_helpers.ads, ada/tests/combine_tests.adb, ada/tests/combine_tests.ads, ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/run_tests.adb.
The gate passed Ada build, format, proof, and six AUnit scenarios; GNATcheck is unavailable. The gate continues through package tests.
Package tests passed. The gate is building the Python wheel and running its install-and-replay check.
Wheel replay passed. The gate has reached MATLAB/Octave checks; no source changes remain.
MATLAB/Octave and Excel checks passed. The gate is running XLL checks.
The gate reached Wine but its runtime directory is read-only; retrying with XDG_RUNTIME_DIR under target, without configuration changes.
- 2026-12-15T07:57:09Z launcher: no commit for 60 s; 1337 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_gum-combine.adb, ada/src/ricemath_gum-combine.ads, ada/src/ricemath_gum-float_helpers.adb, ada/src/ricemath_gum-float_helpers.ads, ada/tests/combine_tests.adb, ada/tests/combine_tests.ads, ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/run_tests.adb.
The gate rerun passed Rust, C, and Go with writable cache and runtime directories. Source files are unchanged.
- 2026-12-15T07:58:42Z launcher: no commit for 60 s; 1430 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_gum-combine.adb, ada/src/ricemath_gum-combine.ads, ada/src/ricemath_gum-float_helpers.adb, ada/src/ricemath_gum-float_helpers.ads, ada/tests/combine_tests.adb, ada/tests/combine_tests.ads, ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/run_tests.adb.
Wine ignores the runtime overrides and still needs read-only /run/user/1000/wine. This blocks the final unrelated XLL harness; Ada checks pass.
- 2026-12-15T08:00:43Z launcher: no commit for 60 s; 1551 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_gum-combine.adb, ada/src/ricemath_gum-combine.ads, ada/src/ricemath_gum-float_helpers.adb, ada/src/ricemath_gum-float_helpers.ads, ada/tests/combine_tests.adb, ada/tests/combine_tests.ads, ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/run_tests.adb.
The gate rerun passed Ada and package tests again; wheel replay is running. The Wine runtime restriction remains confirmed by a focused check.
- 2026-12-15T08:02:14Z launcher: no commit for 60 s; 1641 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_gum-combine.adb, ada/src/ricemath_gum-combine.ads, ada/src/ricemath_gum-float_helpers.adb, ada/src/ricemath_gum-float_helpers.ads, ada/tests/combine_tests.adb, ada/tests/combine_tests.ads, ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/run_tests.adb.
The rerun passed wheel and MATLAB replay. It is approaching the final XLL check, which the Wine runtime restriction blocks.
The gate is finishing XLL static checks before the confirmed Wine runtime failure. No source changes remain.
Finished: size reduction and Ada implementation/tests are complete. Six AUnit tests pass; the full gate is blocked by the read-only Wine runtime directory.

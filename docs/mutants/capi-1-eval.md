Mutants not caught before this row: 85. Killed by this row: 85. Listed as equivalent: 0 (the separate TIMEOUT mutant is treated below).

Tests: `capi/tests/mutants_1_eval.rs`. Derivative tests call the exported C functions with a callback that returns a known cubic model and its Taylor coefficients, and compares the result with the core crate on the same model.

| Location | Mutation | Test that kills it |
|---|---|---|
| `TaylorCallback::eval` line 553 (`i + 1`) | `+` to `*`, `-` | `dual_sensitivities_match_core` (the seed must move to the next input) |
| line 554 (`RM_GUM_MAX_INPUTS * 10`) | `*` to `+`, `/` | `jet_with_max_inputs_matches_core`, `dual_with_many_inputs_matches_core` (64 inputs need the full buffer) |
| lines 558 to 560 (arm 0, guards `k == i`, `k == j`) | delete arm, guard true or false, `==` to `!=` | `jet_directions_match_core` (three inputs, every direction pair) |
| lines 569 to 573 (`s`, `stride == 2`, `i == j`) | `-` to `+`, `/`; `==` to `!=` | `dual_*` and `jet_directions_match_core` (cases `i == j` and `i != j`) |
| lines 571, 577, 581 to 589 (Taylor polynomial) | `+`, `*`, `-` swaps | `jet_directions_match_core` (all nine coefficients are non-zero in the model) |
| `SecondOrderCallback::eval` line 855 (`k + 1`) | `+` to `*`, `-` | `second_order_matches_core` |
| line 860 (`k / n`, `k % n`) | `/` to `%`, `*`; `%` to `+`, `/` | `second_order_matches_core` (inputs with different `u`) |

Equivalent mutants: none found. Line 553 is only used in dual mode (`directions` is `None`); in jet mode the value of `seed` is not read, but the dual tests kill the mutant.

## TIMEOUT mutant

`copy_text` line 103, `end -= 1` to `end /= 1`: division by one leaves `end` unchanged, so `while !text.is_char_boundary(end)` has no iteration limit and runs forever when truncation cuts a multibyte character. The real decrement reaches a character boundary in at most three steps. The private `text_truncation_preserves_utf8_and_final_nul` test and integration `detail_text_truncates_at_exact_capacity` test exercise this case. The mutation run reports TIMEOUT; production code is unchanged.

## Additional boundary checks

`positioned_kinds_and_names_are_exact` checks all seven defined kind names and an unknown kind with zero, positive, and negative upper bytes through the exported helpers. `detail_text_truncates_at_exact_capacity` checks numeric fields and set bits, exact field capacity, UTF-8 truncation, and final NUL bytes. `derivative_errors_preserve_output_and_report_position` checks oversized inputs, missing callbacks, NaN callbacks, and a null input at zero length while preserving output bits. The private text test also checks empty and one-byte buffers and a four-byte character at and beyond capacity.

## Verification

Three complete runs of cargo-mutants 27.1.0 each tested 156 candidates: 133 caught, 22 unviable, zero missed, and the separate `copy_text` timeout. All 85 mutations at the supplied callback locations were individually reported as caught; none are equivalent. Runs use `nice -n 10` and two workers to obey the repository CPU limit. The regression tests pass in less than five seconds each.

The retained gate review identified a perltidy difference in `perl/lib/Math/RiceMath/Gum/Summary.pm` and `perl/t/16-summary.t`. The installed formatter output has been applied under the owner's explicit scope extension; no Perl product logic or gate steps changed. The eight tests in `capi/tests/mutants_1_eval.rs` pass (0.72 seconds for the complete test binary). Verification: `XDG_CACHE_HOME=/tmp/gum-capi-1-eval-cache nice -n 10 bash tools/gate.sh` exits 0 and ends with `GATE GREEN`, including workspace tests, no_std host tests, Go race tests and cross builds, all 152 Perl tests, and all 103 Python package tests. The temporary cache avoids the sandbox's read-only default staticcheck cache. The gate skips microcontroller and WebAssembly target checks because their Rust targets are not installed.

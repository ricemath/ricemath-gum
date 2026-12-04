Mutants not caught before this row: 85. Killed by this row: 85. Listed as equivalent: 0 (the separate TIMEOUT mutant is treated below).

Tests: `capi/tests/mutants_1_eval.rs`. Each test calls the exported C functions with a callback that returns a known cubic model and its Taylor coefficients, and compares the result with the core crate on the same model.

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

`positioned_kinds_and_names_are_exact` checks all seven defined kind names and an unknown kind with zero, positive, and negative upper bytes through the exported helpers. `detail_text_truncates_at_exact_capacity` checks numeric fields and set bits, exact field capacity, UTF-8 truncation, and final NUL bytes. `derivative_errors_preserve_output_and_report_position` checks oversized inputs, missing callbacks, and NaN callbacks while preserving output bits. `derivative_null_and_success_details_are_exact` checks a null input at zero length and complete clearing of dirty detail fields on success. The private text test also checks empty and one-byte buffers and a four-byte character at and beyond capacity.

## Verification

Two complete runs of cargo-mutants 27.1.0 each tested 156 candidates: 133 caught, 22 unviable, zero missed, and the separate `copy_text` timeout. All 85 mutations at the supplied callback locations were individually reported as caught; none are equivalent. Runs use `nice -n 10` and two workers to obey the repository CPU limit. The regression tests pass in less than five seconds each.

The full project gate passes Rust formatting/lints, workspace tests, no_std tests/builds, C checks, and Go checks, then stops at a pre-existing perltidy difference in `perl/lib/Math/RiceMath/Gum.pm` (a blank line after `%home`). That file is unchanged from the supplied reference commit and is outside this row. Go caches need writable paths here; verification used `XDG_CACHE_HOME`, `GOCACHE`, and `GOLANGCI_LINT_CACHE` under `target/`.

Mutants not caught before this row: 85. Killed by this row: 84 (by test; cargo-mutants was not run on this machine). Listed as equivalent: 0 (the 1 TIMEOUT mutant is treated below).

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

`copy_text` line 103, `end -= 1` to `end /= 1`: the loop `while !text.is_char_boundary(end)` has no other limit than the decrement. With `/= 1`, `end` does not change, so the loop runs with no limit when the cut falls inside a multibyte character. In the real code the texts are the `&'static str` names and reasons of the core errors, which are ASCII, so the loop is not reached; no test can reach it through an exported function. The code was not changed in this row. Location for the owner: `capi/src/lib.rs` line 103.

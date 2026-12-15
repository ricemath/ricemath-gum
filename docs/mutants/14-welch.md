Mutants not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

This row changes no production code. `tests/mutants_14_welch.rs` checks the result bits for equal and unequal contributions; it passes with the real code and with the mutant, and guards the fact named below. The mutant was not run with cargo-mutants in this row; the argument is from the code.

| Location in src/welch.rs | Mutation | Code fact that makes it equal |
|---|---|---|
| line 118, col 15 (`effective_degrees_of_freedom`, `s = s + q`) | `+` to `-` | `s` starts at `+0` and is read only by `s = s ± q` and `s * s`, so with round-to-nearest the mutant holds the exact negation of the real sum, and `s * s` has the same bits. |

Mutants not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

Production code is unchanged and this row adds no test file, because no test can tell the one
mutant from the real code. In this session the `cargo mutants` command needed an approval that
was not given. So the mutant was applied by hand, `cargo test --offline` was run (every test
passed with the change), and the change was undone (step 1 of the row, second path).

| Location in src/welch.rs | Mutation | Code fact establishing equivalence |
|---|---|---|
| line 118, col 15 (`effective_degrees_of_freedom`, `s = s + q`) | `+` to `-` | `s` starts at `+0` and is used only as `s * s`, and IEEE 754 round-to-nearest is symmetric in sign (`fl(-a - b) = -fl(a + b)`), so the mutant makes `s` the exact negative of the real sum at each step and `s * s` has the same bits. |

Signed zero: when every `q` before a step is `+0`, the mutant gives `+0 - +0 = +0`, which is the same
value as the real code. Also, the value `s` is never compared or returned on its own. The check
`m <= 0` comes before the loop, and the infinity branch tests `d` only.

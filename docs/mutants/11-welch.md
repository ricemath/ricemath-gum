Mutants not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

This row changes no production code and adds no test file, because no test can tell the mutant
from the real code. The `cargo mutants` command was refused for lack of an approval, so the mutant
was applied by hand, `cargo test --offline --locked` passed with it, and the change was undone.
`9-welch.md` lists the same mutant.

| Location in src/welch.rs | Mutation | Code fact that makes it equal |
|---|---|---|
| line 118, col 15 (`effective_degrees_of_freedom`, `s = s + q`) | `+` to `-` | `s` starts at `+0` and is read only by `s = s ± q` and `s * s`, so with round-to-nearest in `f32` and `f64` (the only types of the sealed trait `Float`) the mutant holds the negated sum (or the same `+0`), and `s * s` has the same bits. |

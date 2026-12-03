Before: 43 uncaught mutants; killed and equivalent counts pending completed mutation checks.

The regression tests are `tests/mutants_1_monte_carlo.rs` and the test-only
`mutant_tests` module in `src/monte_carlo.rs`. Production code is unchanged.
The exact integer Gram matrix, cancellation residuals, sample deviations of
`[-a, 0, a]`, and model evaluation counts supply independent expectations.

The four previously timed-out mutations have no explicit iteration limit:

| Location | Mutation | Loop bound |
|---|---|---|
| `tolerance:313` | `>` to `<` | No iteration limit; for uncertainty above one it decreases the exponent away from termination. |
| `tolerance:314` | `-=` to `+=` | No iteration limit; for uncertainty below one it increases the exponent away from termination. |
| `tolerance:314` | `-=` to `/=` | No iteration limit; dividing the initial zero exponent leaves it zero when uncertainty is below one. |
| `tolerance:316` | `<=` to `>` | No iteration limit; for uncertainty below ten it increases the exponent away from termination. |

Integer overflow may eventually panic for some changed loops; that is not an
iteration limit. This row does not change those loops.

Initially uncaught: 43; killed: 41 (39 by assertions, 2 by timeout); equivalent: 2.

Tests: `tests/mutants_1_monte_carlo.rs` and `src/monte_carlo.rs::mutant_tests`.
Expectations use exact Gram matrices, cancellation residuals, sample deviations of
`[-a, 0, a]`, model evaluation counts, and generated fixture replay.

| Equivalent location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `tolerance:313:31` | `>` to `>=` | At exact decimal equality the first loop decrements once farther and the following loop restores the same exponent. |
| `monte_carlo_adaptive:375:41` | `<` to `<=` | The product cannot equal 100 for either float type at any reachable multiple-of-10000 batch size, as exhaustively checked by `batch_tail_equality_is_unreachable` using the closest probability and its neighbors. |

The original four timeout mutations have no explicit iteration limit:

| Location | Mutation | Loop behavior |
|---|---|---|
| `tolerance:313:31` | `>` to `<` | No iteration limit; for uncertainty above one the exponent decreases away from termination. |
| `tolerance:314:11` | `-=` to `+=` | No iteration limit; for uncertainty below one the exponent increases away from termination. |
| `tolerance:314:11` | `-=` to `/=` | No iteration limit; division leaves the initial zero exponent unchanged for uncertainty below one. |
| `tolerance:316:35` | `<=` to `>` | No iteration limit; for uncertainty below ten the exponent increases away from termination. |
| `tolerance:317:11` | `+=` to `*=` | Newly detected timeout: no iteration limit; multiplication leaves the initial zero exponent unchanged for uncertainty at least ten. |
| `tolerance:317:11` | `+=` to `-=` | Newly detected timeout: no iteration limit; decreasing the exponent prevents exit for uncertainty at least ten. |

The two new timeouts are non-equivalent detections, included in the killed count;
they are not assertion failures. Integer overflow may eventually panic in some
changed loops, but is not an iteration limit. Production code is unchanged.
Mutation runs use cargo-mutants 27.1.0 with two workers to respect the repository
CPU limit; the final run narrows build/test targets to the library and new test.

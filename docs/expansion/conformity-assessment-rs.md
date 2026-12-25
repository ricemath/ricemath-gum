# Conformity assessment in Rust (row GUM-CONFORMITY-ASSESSMENT-RS)

Module `ricemath_gum::conformity` (`src/conformity.rs`, spec in `spec/conformity.yaml` and
`spec/conformity_probability.yaml`, reference values by `tools/oracle/gen_conformity.py`, rows in
`tests/data/conformity.tsv`, tests in `tests/conformity.rs`). Later tasks for the C library and other
languages read the signatures below. All functions are generic over `T: Float` (`f32`, `f64`), allocate
nothing and return `Result<_, Error>`.

Source status: JCGM 106:2012 was not read (not in `docs/sources/`). Each formula is derived from the
definition of probability; the names follow common use. No clause number is cited.

## Signatures

```text
conformity_probability<T>(y, u, nu, lower, upper) -> Result<T, Error>
nonconformance_probability<T>(y, u, nu, lower, upper) -> Result<T, Error>
acceptance_limits<T>(lower, upper, u, min_probability) -> Result<(T, T), Error>
guard_band_simple<T>(expanded_uncertainty, multiplier) -> Result<T, Error>
acceptance_limits_guarded<T>(lower, upper, w) -> Result<(T, T), Error>
decision<T>(y, u, lower, upper, rule: DecisionRule<T>) -> Result<DecisionResult<T>, Error>
measurement_capability_index<T>(lower, upper, u) -> Result<T, Error>
test_uncertainty_ratio<T>(lower, upper, expanded_uncertainty) -> Result<T, Error>
consumer_risk<T>(y0, u0, lower, upper, a_lower, a_upper, u_m) -> Result<T, Error>
producer_risk<T>(y0, u0, lower, upper, a_lower, a_upper, u_m) -> Result<T, Error>
enum Decision { Accept, Reject }
enum DecisionRule<T> { SimpleAcceptance, GuardBand(T), MinProbability(T) }
struct DecisionResult<T> { decision: Decision, probability: T }
```

A tolerance limit that is absent is `-inf` (lower) or `+inf` (upper). `nu = +inf` is the normal
distribution. Error names: `y`, `u`, `nu`, `lower` (NaN or `lower >= upper`), `min_probability`, `p`,
`w`, `expanded_uncertainty`, `multiplier`, `y0`, `u0`, `a_lower`, `u_m`; `NoValue` when no `y` reaches
`min_probability`, and when the risk integral needs more than two million panels.

## Draft specs and names

- `docs/sverif/proposed/conformity_probability.yaml` named `conformity_probability(y, u, nu, lower, upper)`.
  It is built under that name and argument order and the draft moved to `spec/conformity_probability.yaml`.
  It stands for `conformance_probability` and `conformance_probability_t` of the task text; those two
  names were not added. The one-sided forms `conformance_probability_upper` and `_lower` are not separate
  functions: pass `-inf` or `+inf`.
- `guard_band_limits` of `docs/sverif/expansion.md` (candidate 12) is `acceptance_limits_guarded` of the
  task text (same meaning: limits from a guard band). `acceptance_limits` (limits for a minimum
  probability) is a second job and has its own name. The expansion note was not changed.
- `nonconformance_probability` has the argument `nu` too (the task text had none); this follows the draft.

## Method

- Probability: `F(b) - F(a)` with `a`, `b` the standardised limits, written in the nearer tail
  (`F(-a) - F(-b)` for `a >= 0`), so a result of 1e-30 keeps 1e-10 relative accuracy.
- `acceptance_limits`: one-sided `T_U - z u` with `z = normal_quantile(p)`; two-sided by bisection of
  the conformity probability above the midpoint, the other limit is the mirror image.
- Risks: 16-point Gauss-Legendre rule (nodes by the generator, `src/conformity_nodes.rs`) on panels of
  width `min(u0, u_m)` over `y0 +- 10 u0` (the prior mass beyond is about 1e-23). The accepted and the
  rejected probability are both written from tails, with no subtraction from 1.

## Measured accuracy (largest error against mpmath, the generated rows, `cargo test --test conformity -- --nocapture`)

| Function | f64 | f32 |
|---|---|---|
| conformity_probability | 6.1e-16 absolute; 2.6e-14 relative down to 1e-30 | 5.2e-8 absolute; 1.1e-5 relative |
| nonconformance_probability | 1.5e-16 relative | 7.5e-8 relative |
| acceptance_limits | 6.4e-15 absolute | 1.9e-6 absolute |
| consumer_risk | 4.2e-17 absolute | 1.3e-8 absolute |
| producer_risk | 1.7e-16 absolute | 3.9e-8 absolute |

The test bounds are 1e-12 for the risks, 4e-14 for probabilities (f64), 2e-5 and 4e-6 (f32). The task
check values (0.9544997361036416, 0.8413447460672631, 0.8119534519466241, consumer and producer risks
0.012388749307823, 0.040526755531768, 0.002988155243597, 0.137200386226238) are confirmed by the
generator rows (checked by hand against the task text, not typed in a test).

## Left out, with the reason

- Versions with uncertainties (`_u`, `_propagate`): a probability, a decision and a risk are not
  measurands with an uncertainty; the first-order rule would be a difference of densities, a different
  quantity. Not useful, so not built.
- `_f32` functions: every function is generic, so `f32` is the same code.
- Student t distribution in `acceptance_limits`, `decision` and the risks: the task text names the normal
  distribution there. A later row may add `nu`.
- JCGM 106 worked examples and clause numbers: the document is not in `docs/sources/`.
- The C library, wasm and the other language folders: the next tasks.

## Languages (row GUM-CONFORMITY-AND-COMPARISON-C-BINDINGS)

These languages have the functions of this note now: Go, Ada, JavaScript (WebAssembly), the Excel add-in, C (`capi/`), Python, Fortran, C#, Java and R.
Not yet: Perl (a pure Perl port), MATLAB and Octave, COBOL and the Excel XLL.

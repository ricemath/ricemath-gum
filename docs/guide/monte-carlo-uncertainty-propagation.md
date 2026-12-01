# Propagate input distributions with Monte Carlo

Propagate measurement uncertainty by Monte Carlo (JCGM 101) to estimate a mean, standard uncertainty, equal-tail and shortest coverage intervals in the output quantity unit.
```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{
        Distribution, Model, RandomSource, Scalar, mc_summary, monte_carlo_fixed,
    };
    struct First;
    impl Model<f64> for First {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0]
        }
    }
    // A deterministic demonstration stream, as in the crate's rustdoc example.
    struct Counter(u64);
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let inputs = [Distribution::Rectangular {
        lower: 0.0,
        upper: 1.0,
    }]; // m.
    let mut rng = Counter(0); // Supply a tested random generator for actual measurements.
    let mut x = [0.0]; // One input value in m.
    let mut values = [0.0; 1000]; // Chosen trial count; output values in m.
    let s = monte_carlo_fixed(&First, &inputs, &mut rng, 0.95, &mut x, &mut values)?;
    let replay = mc_summary(&mut values, 0.95)?; // Summarize existing values directly.
    println!(
        "mean = {} m; u = {} m; symmetric = [{}, {}] m; shortest = [{}, {}] m",
        s.mean,
        s.standard_uncertainty,
        s.symmetric_low,
        s.symmetric_high,
        s.shortest_low,
        s.shortest_high
    );
    assert_eq!(s.mean.to_bits(), replay.mean.to_bits());
    assert!(s.symmetric_low <= s.symmetric_high);
    assert!(s.shortest_low <= s.shortest_high);
    Ok(())
}
```

## Inputs

Y is the output unit; Xᵢ is input i's unit. `f32` and `f64` are supported.
| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `inputs`, `x` | Xᵢ | Nonempty distributions; one work value per input, else `InvalidInput`. Fixed and adaptive calls sample independent inputs. |
| Distribution parameters | Xᵢ; degrees of freedom: 1 | Finite; standard deviation/scale nonnegative; upper > lower; triangular mode within bounds; Student t degrees of freedom positive. Otherwise `InvalidInput`. |
| `rng` | 1 | Caller implements `RandomSource::next_u64` with uniform random bits. |
| `p` | 1 | Finite, strictly between 0 and 1; otherwise `InvalidInput`. |
| `values` | Y | Caller buffer; fixed trial count is its length. Summary requires finite values, at most `u32::MAX` entries, and enough entries for `p`; otherwise `InvalidInput`. |
| `significant_digits` (adaptive) | 1 | Integer from 1 to 15; otherwise `InvalidInput`. |

Use `sample` for one draw from `Distribution::Normal`, `Rectangular` (uniform), `Triangular`, `Arcsine` or `StudentT`. `uniform_open` maps random bits into (0, 1). Normal sampling uses Box-Muller; Student t uses a Marsaglia-Tsang gamma sampler. Student t scale is not its standard deviation.

## Errors

Correct the named parameter for `InvalidInput`. `NoValue` covers nonfinite samples, model values or summaries. The gamma sampler can return `NoConvergence`. Adaptive Monte Carlo also returns `NoConvergence` when its buffer fills before stability; increase capacity or review the requested digits. `Error` is non-exhaustive; retain a fallback arm when matching it.

## Accuracy

The [validation report](../validation-report.json) records zero `worst` for fixed and adaptive runs because their fixtures use statistical absolute bounds, not `eps * scale` errors. Zero does not mean exact simulation. The [Monte Carlo spec](../../spec/monte_carlo.yaml) states six standard errors for fixed runs and four numerical tolerances for adaptive runs; no independent route X Monte Carlo package was run. [Sampling](../../spec/sampling.yaml) and [summary](../../spec/summary.yaml) have separate validation. See [validation limits](../../PLAN.md).

## Pitfalls

`mc_summary` sorts values in place. Its standard uncertainty is the sample standard deviation, not the standard error of the mean. Interval endpoints are sampled values without interpolation. Probabilistically symmetric means equal-tail; the shortest interval can differ for skewed outputs. Reusing a seed reproduces a stream, but does not establish its quality.

To stop on numerical stability, use `monte_carlo_adaptive` with the same arguments, adding `significant_digits` after `p`. It returns `McResult` with `summary`, `trials`, `batches` and `numerical_tolerance`. It uses batches of 10000 c trials, with c the smallest positive integer satisfying batch_size × (1 − p) ≥ 100. Supply capacity for multiple batches. Its stopping rule checks the mean, standard uncertainty and symmetric interval ends; it does not certify the shortest interval. The implemented procedure is stated in the crate; JCGM source text was not read.

## Related

[Guide index](index.md); [complete GUM budget](measurement-uncertainty-budget.md). API and ranges: [Monte Carlo](../../spec/monte_carlo.yaml), [sampling](../../spec/sampling.yaml), [summary](../../spec/summary.yaml) specs. Dependency setup: [README](../../README.md).

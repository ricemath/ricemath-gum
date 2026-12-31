# Worked examples

These examples show how uncertainty functions support routine measurements.

## Estimate uncertainty in a rectangular plate area

A plate measures 2 m by 3 m. Each length has standard uncertainty 0.1 m and 0.2 m.
The sensitivity coefficients are 3 m/m and 2 m/m.

```rust
use ricemath_gum::combined_standard_uncertainty;
let c = [3.0_f64, 2.0];
let u = [0.1, 0.2];
let uc = combined_standard_uncertainty(&c, &u)?;
println!("combined standard uncertainty = {uc} m²");
```

```python
from ricemath_gum import combined_standard_uncertainty
c = [3.0, 2.0]
u = [0.1, 0.2]
uc = combined_standard_uncertainty(c, u)
print(f"combined standard uncertainty = {uc} m²")
```

Printed result:

```text
combined standard uncertainty = 0.5 m²
```

The area result is uncertain by 0.5 m² at one standard uncertainty.

## Check a calibration result with finite degrees of freedom

A calibrated length has standard uncertainty 0.1 mm. Its input evaluation has 10 degrees of freedom.
Use 95% coverage to calculate expanded uncertainty.

```rust
use ricemath_gum::{effective_degrees_of_freedom, expanded_uncertainty};
let c = [1.0_f64];
let u = [0.1];
let nu = [10.0];
let effective = effective_degrees_of_freedom(&c, &u, &nu)?;
let expanded = expanded_uncertainty(0.1, 0.95, effective)?;
println!("effective degrees of freedom = {effective}; expanded uncertainty = {expanded} mm");
```

```python
from ricemath_gum import effective_degrees_of_freedom, expanded_uncertainty
c = [1.0]
u = [0.1]
nu = [10.0]
effective = effective_degrees_of_freedom(c, u, nu)
expanded = expanded_uncertainty(0.1, 0.95, effective)
print(f"effective degrees of freedom = {effective}; expanded uncertainty = {expanded} mm")
```

Printed result:

```text
effective degrees of freedom = 10; expanded uncertainty = 0.3159111457341081 mm
```

The expanded interval is wider because the degrees of freedom are finite.

## Propagate a measured voltage by Monte Carlo

A voltage measurement has normal distribution with mean 5 V and standard deviation 0.2 V.
Run 1000 trials with a fixed random stream to make this example repeatable.

```rust
use ricemath_gum::{Distribution, Model, RandomSource, Scalar, monte_carlo_fixed};
struct Identity;
impl Model<f64> for Identity {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S { x[0] }
}
struct Counter(u64);
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let input = [Distribution::Normal { mean: 5.0, standard_deviation: 0.2 }];
let mut rng = Counter(0);
let mut x = [0.0];
let mut values = [0.0; 1000];
let summary = monte_carlo_fixed(&Identity, &input, &mut rng, 0.95, &mut x, &mut values)?;
println!("trials = 1000; mean = {:.6} V", summary.mean);
```

```python
from ricemath_gum import Distribution, monte_carlo_fixed
input = [Distribution.normal(5.0, 0.2)]
summary = monte_carlo_fixed(lambda x: x[0], input, seed=0, probability=0.95, trials=1000)
print(f"trials = 1000; mean = {summary.mean:.6f} V")
```

Printed result:

```text
trials = 1000; mean = 5.000000 V
```

The mean summarizes simulated voltage values; the measured quantity remains in volts.

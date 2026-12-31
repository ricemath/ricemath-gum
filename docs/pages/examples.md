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
effective degrees of freedom = 10; expanded uncertainty = 0.2228138851986275 mm
```

The expanded interval is wider because the degrees of freedom are finite.

## Find a voltage limit for a 95 percent normal interval

A voltage reading has standard uncertainty 0.2 V.
Find the standard normal coverage factor for a central 95% interval.

```rust
use ricemath_gum::{coverage_factor, expanded_uncertainty};
let uc = 0.2_f64;
let k = coverage_factor(0.95, f64::INFINITY)?;
let expanded = expanded_uncertainty(uc, 0.95, f64::INFINITY)?;
println!("coverage factor = {k}; expanded uncertainty = {expanded} V");
```

```python
from ricemath_gum import coverage_factor, expanded_uncertainty
uc = 0.2
k = coverage_factor(0.95, float("inf"))
expanded = expanded_uncertainty(uc, 0.95, float("inf"))
print(f"coverage factor = {k}; expanded uncertainty = {expanded} V")
```

Printed result:

```text
coverage factor = 1.9599639845400538; expanded uncertainty = 0.3919927969080108 V
```

The interval extends about 0.392 V on either side of the reported value.

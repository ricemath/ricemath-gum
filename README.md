# ricemath-gum

The [bibliography](https://github.com/ricemath/ricemath-gum/blob/main/docs/bibliography/README.md) names the source of each function.

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

Perl users: install the module with `cpanm Math::RiceMath::Gum`. See [docs/perl.md](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md).

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

`ricemath-gum` is a Rust crate. It calculates measurement uncertainty.
It gives combined standard uncertainty, effective degrees of freedom, coverage factors, expanded uncertainty and coverage intervals.
It is for engineers and scientists who make uncertainty budgets.
It uses the GUM (JCGM 100), the Welch-Satterthwaite formula and the Monte Carlo method of GUM Supplement 1 (JCGM 101).

- `no_std`: disable the default `std` feature to use the crate without the standard library.
- No allocation: the library allocates nothing. You supply the work slices and a `RandomSource` for sampling.
- No unsafe code with the default features.
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental math uses `libm`.

## Install

See [worked examples](docs/pages/examples.md) for measurement tasks and results.

Run this command in your project:

```sh
cargo add ricemath-gum
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-gum = "0.1"
```

For `no_std`, use `ricemath-gum = { version = "0.1", default-features = false }`.

To enable SIMD for the four Type B batch functions, use:

```toml
ricemath-gum = { version = "0.1", features = ["simd"] }
```

The `simd` feature is off by default. It uses AVX2 on x86-64 or NEON on ARM64.
With `std`, AVX2 is detected at run time. Without `std`, AVX2 needs the target feature.
Other targets use the scalar kernel. SIMD results have the same bits as the scalar function.
The kernels keep the scalar operation order and do not use fused multiply-add.
See [the measured batch benchmarks](docs/benchmarks.md) for timings and the repeat command.

- Supported Rust: version 1.85 or newer, edition 2024.
- Supported platforms: every platform that Rust 1.85 supports, with or without the standard library. The only dependency is `libm`.
- Import line: `use ricemath_gum::{combined_standard_uncertainty, expanded_uncertainty};`. Every function, struct, enum and trait is at the crate root.
- Ada: the native Ada 2022 port is in `ada/`. The package is not on the Alire index yet. The Ada page has the steps to build it from the source: [the Ada page](docs/ada.md#install).

## Quick start

The first program gets a result.
It combines the standard uncertainties of a product model.
You supply the sensitivity coefficients and the standard uncertainties of the inputs.
The program returns `Result<(), ricemath_gum::Error>`. Put it in a function with that return type.

```rust
use ricemath_gum::{combined_standard_uncertainty, expanded_uncertainty};
// y = x1 * x2 at x1 = 2, x2 = 3; c = (3, 2).
let c = [3.0_f64, 2.0];
// Standard uncertainties in the respective input units.
let u = [0.1, 0.2];
let uc = combined_standard_uncertainty(&c, &u)?;
let expanded = expanded_uncertainty(uc, 0.95, f64::INFINITY)?;
// uc and expanded have the unit of y;
// probability and factor have no unit.
println!("combined = {uc}, expanded = {expanded}");
Ok(())
```

Printed result:

```text
combined = 0.5, expanded = 0.9799819922700269
```

The second program shows an error.
A standard uncertainty must not be negative, so the function returns `Error::InvalidInput`.

```rust
use ricemath_gum::{Error, combined_standard_uncertainty};
let c = [3.0_f64, 2.0];
let u = [0.1, -0.2]; // A negative standard uncertainty is not valid.
match combined_standard_uncertainty(&c, &u) {
    Ok(uc) => println!("combined = {uc}"),
    Err(Error::InvalidInput { name, reason }) => {
        println!("bad input {name}: {reason}");
    }
    Err(error) => println!("error: {error}"),
}
Ok(())
```

Printed result:

```text
bad input u: each value must be finite and at least 0
```

## Functions

Withdrawn: `score_class` has no clear free source and returns an error. See [docs/WITHDRAWN.md](docs/WITHDRAWN.md).

The crate has no units of its own. Here `Y` is the output unit and `X_i` is the unit of input `i`.
`c_i` has units `Y/X_i`. `u_i` and `x_i` have units `X_i`.
Probabilities, correlation coefficients, coverage factors and degrees of freedom have no unit (unit 1).
Buffers use the units of their values or derivatives.
Each function works with `f32` and `f64`. The sections below show `f64`.
Each name in the table links to its section.
To choose a function by question, use the [guide index](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/index.md).

- [Combine standard uncertainties with correlation or covariance](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/combine-standard-uncertainties.md): first-order propagation.
- [Compute sensitivity coefficients and second-order uncertainty](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/sensitivity-coefficients-and-second-order-uncertainty.md): dual numbers and jets for independent normal inputs.
- [Compute effective degrees of freedom](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/welch-satterthwaite-degrees-of-freedom.md): Welch-Satterthwaite and Type B evaluations.
- [Compute normal and Student t probabilities and quantiles](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/normal-and-student-t-quantiles.md): standard distributions with real degrees of freedom.
- [Compute coverage factors and expanded uncertainty](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/coverage-factors-and-expanded-uncertainty.md): symmetric coverage from the t or normal distribution.
- [Compute a complete uncertainty budget](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/measurement-uncertainty-budget.md): model estimate, sensitivities, combined and expanded uncertainty.
- [Propagate input distributions with Monte Carlo](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/monte-carlo-uncertainty-propagation.md): sampling, fixed or adaptive trials, symmetric and shortest intervals.

- [`combined_standard_uncertainty`](#combined_standard_uncertainty): returns combined standard uncertainty (`Y`); inputs `c_i` (`Y/X_i`), `u_i` (`X_i`). First-order propagation for independent inputs.
- [`combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated): returns combined standard uncertainty (`Y`); inputs `c_i` (`Y/X_i`), `u_i` (`X_i`), `r_ij` (1). Row-major correlation matrix.
- [`combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance): returns combined standard uncertainty (`Y`); inputs `c_i` (`Y/X_i`), `v_ij` (`X_i X_j`). Row-major covariance matrix.
- [`sensitivity_coefficients`](#sensitivity_coefficients): returns model value (`Y`); writes `c_i` (`Y/X_i`); inputs model, `x_i` (`X_i`), dual work and coefficient buffers. First derivatives by dual numbers; no step size.
- [`mixed_derivatives`](#mixed_derivatives): returns value (`Y`), derivatives through order three (`Y` divided by the differentiated input units); inputs model, `x_i` (`X_i`), indices `i`, `j` (1), jet buffer. Two differentiation directions.
- [`second_order_standard_uncertainty`](#second_order_standard_uncertainty): returns combined standard uncertainty (`Y`); inputs model, `x_i`, `u_i` (`X_i`), jet buffer. Includes second-order terms for independent normal inputs.
- [`effective_degrees_of_freedom`](#effective_degrees_of_freedom): returns effective degrees of freedom (1); inputs `c_i` (`Y/X_i`), `u_i` (`X_i`), `nu_i` (1). Welch-Satterthwaite; independent inputs.
- [`type_b_degrees_of_freedom`](#type_b_degrees_of_freedom): returns type B degrees of freedom (1); inputs relative uncertainty of the standard uncertainty (1). Zero relative uncertainty gives positive infinity.
- [`normal_cdf`](#normal_cdf): returns cumulative probability (1); inputs standard normal variate `z` (1). Accepts infinite variates.
- [`normal_quantile`](#normal_quantile): returns standard normal quantile (1); inputs cumulative probability `p` (1). Inverse standard normal CDF.
- [`student_t_cdf`](#student_t_cdf): returns cumulative probability (1); inputs t variate (1), `nu` (1). Finite, positive real degrees of freedom.
- [`student_t_quantile`](#student_t_quantile): returns t quantile (1); inputs cumulative probability `p`, `nu` (1). Finite, positive real degrees of freedom.
- [`coverage_factor`](#coverage_factor): returns coverage factor `k` (1); inputs coverage probability `p`, `nu` (1). Symmetric t coverage; normal when `nu` is infinite.
- [`expanded_uncertainty`](#expanded_uncertainty): returns expanded uncertainty (`Y`); inputs combined uncertainty (`Y`), `p`, `nu` (1). Combined standard uncertainty times coverage factor.
- [`coverage_probability`](#coverage_probability): returns coverage probability (1); inputs coverage factor `k`, `nu` (1). Probability within the symmetric interval.
- [`uncertainty_budget`](#uncertainty_budget): returns estimate, combined and expanded uncertainty (`Y`); degrees of freedom and factor (1); writes `c_i` (`Y/X_i`); inputs model, `x_i`, `u_i` (`X_i`), `nu_i`, optional `r_ij`, `p` (1), buffers. Correlation requires all input degrees of freedom infinite.
- [`uniform_open`](#uniform_open): returns uniform variate in `(0, 1)` (1); inputs random bits (`u64`, unit 1). Converts bits; does not supply a random source.
- [`sample`](#sample): returns sample (distribution quantity unit); inputs distribution location, bounds, mode, scale or standard deviation (quantity unit); degrees of freedom (1); random source. Normal, rectangular, triangular, arcsine or t; Box-Muller and Marsaglia-Tsang methods.
- [`mc_summary`](#mc_summary): returns mean, standard uncertainty and interval endpoints (`Y`); inputs mutable model values (`Y`), coverage probability `p` (1). Sorts values in place; symmetric and shortest intervals.
- [`monte_carlo_fixed`](#monte_carlo_fixed): returns monte Carlo summary (all fields `Y`); inputs model, independent input distributions (`X_i`), random source, `p` (1), buffers. Trial count equals the values buffer length.
- [`monte_carlo_adaptive`](#monte_carlo_adaptive): returns summary and numerical tolerance (`Y`), trial and batch counts (1); inputs as fixed trials, plus significant digits (1). Caller buffer limits the adaptive run.

The examples in the sections below use a model of two inputs. Its output is the product of the inputs:

```rust
use ricemath_gum::{Model, Scalar};
struct Product;
impl Model<f64> for Product {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1]
    }
}
println!("eval = {}", Product.eval(&[2.0_f64, 3.0]));
Ok(())
```

Printed result:

```text
eval = 6
```

### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.
- **Call:**

```rust,ignore
pub fn combined_standard_uncertainty<T: Float>(
    c: &[T],
    u: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&[T]`; unit `Y/X_i`; Sensitivity coefficients. Limits: Finite; at least one value.
- `u`: type `&[T]`; unit `X_i`; Standard uncertainties of the inputs. Limits: Finite, not negative; same length as `c`.

- **Result:** `T`, in the unit `Y`. The combined standard uncertainty.
- **Errors:** `InvalidInput` when a value is NaN or infinite, when a standard uncertainty is negative, when a list is empty or when the lists have different lengths. Correct the lists. `NoValue` when the result cannot be represented. Use smaller values.
- **Example:**

```rust
use ricemath_gum::combined_standard_uncertainty;
let c = [3.0_f64, 2.0];
let u = [0.1, 0.2];
println!("{}", combined_standard_uncertainty(&c, &u)?);
Ok(())
```

Printed result:

```text
0.5
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root (first-order law of propagation, JCGM 100).

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.
- **Call:**

```rust,ignore
pub fn combined_standard_uncertainty_correlated<T: Float>(
    c: &[T],
    u: &[T],
    r: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&[T]`; unit `Y/X_i`; Sensitivity coefficients. Limits: Finite; at least one value.
- `u`: type `&[T]`; unit `X_i`; Standard uncertainties of the inputs. Limits: Finite, not negative; same length as `c`.
- `r`: type `&[T]`; unit 1; Correlation matrix, row by row. Limits: Length n times n; symmetric; diagonal entries 1; entries from -1 to 1.

- **Result:** `T`, in the unit `Y`. The combined standard uncertainty.
- **Errors:** `InvalidInput` when a list is empty or has the wrong length, when a value is not finite, or when `r` is not symmetric, has a diagonal entry other than 1, or has an entry outside -1 to 1. Correct the matrix. `NoValue` when the matrix gives a negative variance. Use a matrix that is positive semidefinite.
- **Example:**

```rust
use ricemath_gum::combined_standard_uncertainty_correlated;
let c = [1.0_f64, 1.0];
let u = [0.1, 0.2];
let r = [1.0, 0.5, 0.5, 1.0]; // Row by row.
println!("{}", combined_standard_uncertainty_correlated(&c, &u, &r)?);
Ok(())
```

Printed result:

```text
0.2645751311064591
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.
- **Call:**

```rust,ignore
pub fn combined_standard_uncertainty_covariance<T: Float>(
    c: &[T],
    v: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&[T]`; unit `Y/X_i`; Sensitivity coefficients. Limits: Finite; at least one value.
- `v`: type `&[T]`; unit `X_i X_j`; Covariance matrix, row by row. Limits: Length n times n; symmetric; diagonal entries not negative.

- **Result:** `T`, in the unit `Y`. The combined standard uncertainty.
- **Errors:** `InvalidInput` when a list is empty or has the wrong length, when a value is not finite, or when `v` is not symmetric or has a negative diagonal entry. Correct the matrix. `NoValue` when the matrix gives a negative variance. Use a matrix that is positive semidefinite.
- **Example:**

```rust
use ricemath_gum::combined_standard_uncertainty_covariance;
let c = [1.0_f64, 1.0];
let v = [0.01, 0.01, 0.01, 0.04]; // Row by row.
println!("{}", combined_standard_uncertainty_covariance(&c, &v)?);
Ok(())
```

Printed result:

```text
0.2645751311064591
```

- **Method:** It takes the square root of the sum of coefficient, coefficient and covariance for every pair of inputs.

### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.
- **Call:**

```rust,ignore
pub fn sensitivity_coefficients<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    work: &mut [Dual<T>],
    c: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

- `model`: type `&M` where `M: Model<T>`; unit n/a; Your model. Limits: The trait is described below.
- `x`: type `&[T]`; unit `X_i`; Input estimates. Limits: Finite; at least one value.
- `work`: type `&mut [Dual<T>]`; unit n/a; Work list. Limits: Same length as `x`.
- `c`: type `&mut [T]`; unit `Y/X_i`; The function writes the coefficients here. Limits: Same length as `x`.

- **Result:** `T`, in the unit `Y`. The value of the model at `x`. The function also fills `c`.
- **Errors:** `InvalidInput` when `x` is empty, a value is not finite, or a list has the wrong length. Correct the lists. `NoValue` when the model gives a value that is not finite. Check the model and the inputs.
- **Types that this function uses:**
  - `Model<T>`: a trait with one method, `fn eval<S: Scalar<T>>(&self, x: &[S]) -> S`. Write the model one time with it. The crate runs it with plain numbers, dual numbers and jets.
  - `Scalar<T>`: the trait of the number types that a model can use. It has the usual arithmetic and math functions. `Scalar::constant(v)` makes a value with no derivative.
  - `Dual<T>`: a value and its first derivative. Fields: `value: T` (the value of the expression) and `derivative: T` (its derivative).
- **Example:**

```rust
use ricemath_gum::{Dual, Model, Scalar, sensitivity_coefficients};
struct Product;
impl Model<f64> for Product {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1]
    }
}
let x = [2.0_f64, 3.0];
let mut work = [Dual::constant(0.0); 2];
let mut c = [0.0; 2];
let y = sensitivity_coefficients(&Product, &x, &mut work, &mut c)?;
println!("y = {y}, c = {c:?}");
Ok(())
```

Printed result:

```text
y = 6, c = [3.0, 2.0]
```

- **Method:** It runs the model one time for each input with dual numbers. This gives exact first derivatives and needs no step size.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.
- **Call:**

```rust,ignore
pub fn mixed_derivatives<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    i: usize,
    j: usize,
    work: &mut [Jet<T>],
) -> Result<Derivatives<T>, Error>
```

- **Inputs:**

- `model`: type `&M` where `M: Model<T>`; unit n/a; Your model. Limits: See `sensitivity_coefficients`.
- `x`: type `&[T]`; unit `X_i`; Input estimates. Limits: Finite; at least one value.
- `i`: type `usize`; unit 1; Index of the first input. Limits: From 0 to the length of `x` minus 1.
- `j`: type `usize`; unit 1; Index of the second input. Limits: From 0 to the length of `x` minus 1; may equal `i`.
- `work`: type `&mut [Jet<T>]`; unit n/a; Work list. Limits: Same length as `x`.

- **Result:** `Derivatives<T>`. A derivative has the unit `Y` divided by the units of the inputs that it differentiates. Fields:
  - `value`: the model value.
  - `d_i`, `d_j`: the first derivatives in input `i` and in input `j`.
  - `d_ii`, `d_ij`, `d_jj`: the second derivatives. `d_ij` is the mixed one.
  - `d_iii`, `d_iij`, `d_ijj`, `d_jjj`: the third derivatives.
  - `Jet<T>` (the work type) holds the ten Taylor coefficients in the field `coefficients: [T; 10]`.
- **Errors:** `InvalidInput` when `x` is empty, a value is not finite, `i` or `j` is not less than the length of `x`, or `work` has the wrong length. Correct the arguments. `NoValue` when the model gives a value that is not finite.
- **Example:**

```rust
use ricemath_gum::{Jet, Model, Scalar, mixed_derivatives};
struct Product;
impl Model<f64> for Product {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1]
    }
}
let x = [2.0_f64, 3.0];
let mut work = [Jet::constant(0.0); 2];
let d = mixed_derivatives(&Product, &x, 0, 1, &mut work)?;
println!("{d:?}");
Ok(())
```

Printed result:

```text
Derivatives { value: 6.0, d_i: 3.0, d_j: 2.0, d_ii: 0.0, d_ij: 1.0, d_jj: 0.0, d_iii: 0.0, d_iij: 0.0, d_ijj: 0.0, d_jjj: 0.0 }
```

- **Method:** It runs the model one time with jets. A jet carries the derivatives through each step of the calculation (truncated Taylor series).

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.
- **Call:**

```rust,ignore
pub fn second_order_standard_uncertainty<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    u: &[T],
    work: &mut [Jet<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `model`: type `&M` where `M: Model<T>`; unit n/a; Your model. Limits: See `sensitivity_coefficients`.
- `x`: type `&[T]`; unit `X_i`; Input estimates. Limits: Finite; at least one value.
- `u`: type `&[T]`; unit `X_i`; Standard uncertainties. Limits: Finite, not negative; same length as `x`.
- `work`: type `&mut [Jet<T>]`; unit n/a; Work list. Limits: Same length as `x`.

- **Result:** `T`, in the unit `Y`. The combined standard uncertainty with the second-order terms.
- **Errors:** `InvalidInput` when `x` is empty, a value is not finite, a standard uncertainty is negative, or a list has the wrong length. Correct the lists. `NoValue` when the model gives a value that is not finite, or the variance is negative.
- **Example:**

```rust
use ricemath_gum::{
    Jet, Model, Scalar, second_order_standard_uncertainty,
};
struct Product;
impl Model<f64> for Product {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1]
    }
}
let x = [2.0_f64, 3.0];
let u = [0.1, 0.2];
let mut work = [Jet::constant(0.0); 2];
println!(
    "{}",
    second_order_standard_uncertainty(&Product, &x, &u, &mut work)?
);
Ok(())
```

Printed result:

```text
0.5003998401278722
```

- **Method:** It adds second-order terms to the first-order law of propagation. The inputs must be independent and normal (JCGM 100).

### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.
- **Call:**

```rust,ignore
pub fn effective_degrees_of_freedom<T: Float>(
    c: &[T],
    u: &[T],
    nu: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&[T]`; unit `Y/X_i`; Sensitivity coefficients. Limits: Finite; at least one value.
- `u`: type `&[T]`; unit `X_i`; Standard uncertainties. Limits: Finite, not negative; same length as `c`.
- `nu`: type `&[T]`; unit 1; Degrees of freedom of each input. Limits: Positive; infinity is allowed; same length as `c`.

- **Result:** `T`, no unit. The effective degrees of freedom.
- **Errors:** `InvalidInput` when a list is empty or has the wrong length, a value is not finite, a standard uncertainty is negative, or a degrees-of-freedom value is not positive. Correct the lists. `NoValue` when all contributions are zero. Give at least one input an uncertainty above zero.
- **Example:**

```rust
use ricemath_gum::effective_degrees_of_freedom;
let c = [3.0_f64, 2.0];
let u = [0.1, 0.2];
let nu = [4.0, 9.0];
println!("{}", effective_degrees_of_freedom(&c, &u, &nu)?);
Ok(())
```

Printed result:

```text
12.835139760410726
```

- **Method:** It uses the Welch-Satterthwaite formula (Welch 1947, Satterthwaite 1946).

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.
- **Call:**

```rust,ignore
pub fn type_b_degrees_of_freedom<T: Float>(
    relative_uncertainty: T,
) -> Result<T, Error>
```

- **Inputs:**

- `relative_uncertainty`: type `T`; unit 1; How uncertain the standard uncertainty is, as a fraction of its value. Limits: Finite; not negative; 0 gives infinity.

- **Result:** `T`, no unit. The degrees of freedom of a Type B evaluation.
- **Errors:** `InvalidInput` when the value is NaN, infinite or negative. Give a finite fraction that is zero or more.
- **Example:**

```rust
use ricemath_gum::type_b_degrees_of_freedom;
println!("{}", type_b_degrees_of_freedom(0.25_f64)?);
Ok(())
```

Printed result:

```text
8
```

- **Method:** It uses degrees of freedom = 1 / (2 r squared), where r is the relative uncertainty (JCGM 100).

### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.
- **Call:**

```rust,ignore
pub fn normal_cdf<T: Float>(z: T) -> Result<T, Error>
```

- **Inputs:**

- `z`: type `T`; unit 1; A value of the standard normal variable. Limits: Not NaN; infinity is allowed.

- **Result:** `T`, no unit. The probability, from 0 to 1.
- **Errors:** `InvalidInput` when `z` is NaN. Give a number.
- **Example:**

```rust
use ricemath_gum::normal_cdf;
println!("{}", normal_cdf(1.96_f64)?);
Ok(())
```

Printed result:

```text
0.9750021048517795
```

- **Method:** It uses the complementary error function: 0.5 times erfc of minus z over the square root of 2.

### `normal_quantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.
- **Call:**

```rust,ignore
pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error>
```

- **Inputs:**

- `p`: type `T`; unit 1; Cumulative probability. Limits: Finite; strictly between 0 and 1.

- **Result:** `T`, no unit. The value `z` with `normal_cdf(z) = p`.
- **Errors:** `InvalidInput` when `p` is not finite, or is 0 or less, or is 1 or more. Give a probability inside (0, 1). `NoConvergence` when the iteration reaches its limit.
- **Example:**

```rust
use ricemath_gum::normal_quantile;
println!("{}", normal_quantile(0.975_f64)?);
Ok(())
```

Printed result:

```text
1.9599639845400538
```

- **Method:** It solves the inverse of the standard normal distribution function by a bracketing iteration in the smaller tail.

### `student_t_cdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.
- **Call:**

```rust,ignore
pub fn student_t_cdf<T: Float>(t: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

- `t`: type `T`; unit 1; A value of the t variable. Limits: Not NaN; infinity is allowed.
- `nu`: type `T`; unit 1; Degrees of freedom. Limits: Finite; greater than 0.

- **Result:** `T`, no unit. The probability, from 0 to 1.
- **Errors:** `InvalidInput` when `t` is NaN, or `nu` is not finite or not positive. Correct the numbers. `NoConvergence` when the iteration reaches its limit.
- **Example:**

```rust
use ricemath_gum::student_t_cdf;
println!("{}", student_t_cdf(2.0_f64, 5.0)?);
Ok(())
```

Printed result:

```text
0.9490302605850708
```

- **Method:** It uses the regularized incomplete beta function.

### `student_t_quantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.
- **Call:**

```rust,ignore
pub fn student_t_quantile<T: Float>(p: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

- `p`: type `T`; unit 1; Cumulative probability. Limits: Finite; strictly between 0 and 1.
- `nu`: type `T`; unit 1; Degrees of freedom. Limits: Finite; greater than 0.

- **Result:** `T`, no unit. The value `t` with `student_t_cdf(t, nu) = p`.
- **Errors:** `InvalidInput` when `p` is outside (0, 1), or `nu` is not finite or not positive. Correct the numbers. `NoConvergence` when the iteration reaches its limit.
- **Example:**

```rust
use ricemath_gum::student_t_quantile;
println!("{}", student_t_quantile(0.975_f64, 5.0)?);
Ok(())
```

Printed result:

```text
2.5705818356363146
```

- **Method:** It inverts `student_t_cdf` by a bracketing iteration in the smaller tail.

### `coverage_factor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.
- **Call:**

```rust,ignore
pub fn coverage_factor<T: Float>(p: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

- `p`: type `T`; unit 1; Coverage probability. Limits: Finite; strictly between 0 and 1.
- `nu`: type `T`; unit 1; Degrees of freedom. Limits: Greater than 0; positive infinity selects the normal distribution.

- **Result:** `T`, no unit. The coverage factor `k`.
- **Errors:** `InvalidInput` when `p` is outside (0, 1), or `nu` is NaN or not positive. Correct the numbers. `NoConvergence` when the iteration reaches its limit.
- **Example:**

```rust
use ricemath_gum::coverage_factor;
println!("{}", coverage_factor(0.95_f64, 10.0)?);
Ok(())
```

Printed result:

```text
2.228138851986275
```

- **Method:** It takes the two-sided quantile of the Student t distribution, or of the normal distribution when `nu` is infinite (JCGM 100).

### `expanded_uncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.
- **Call:**

```rust,ignore
pub fn expanded_uncertainty<T: Float>(
    u_c: T,
    p: T,
    nu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `u_c`: type `T`; unit `Y`; Combined standard uncertainty. Limits: Finite; not negative.
- `p`: type `T`; unit 1; Coverage probability. Limits: Finite; strictly between 0 and 1.
- `nu`: type `T`; unit 1; Degrees of freedom. Limits: Greater than 0; positive infinity selects the normal distribution.

- **Result:** `T`, in the unit `Y`. The expanded uncertainty.
- **Errors:** `InvalidInput` when `u_c` is negative or not finite, `p` is outside (0, 1), or `nu` is not valid. Correct the numbers. `NoValue` when the product is too large to represent.
- **Example:**

```rust
use ricemath_gum::expanded_uncertainty;
println!("{}", expanded_uncertainty(0.5_f64, 0.95, 10.0)?);
Ok(())
```

Printed result:

```text
1.1140694259931374
```

- **Method:** It multiplies the combined standard uncertainty by the coverage factor.

### `coverage_probability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.
- **Call:**

```rust,ignore
pub fn coverage_probability<T: Float>(k: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

- `k`: type `T`; unit 1; Coverage factor. Limits: Not NaN; not negative; positive infinity gives probability 1.
- `nu`: type `T`; unit 1; Degrees of freedom. Limits: Greater than 0; positive infinity selects the normal distribution.

- **Result:** `T`, no unit. The probability that the true value is inside the symmetric interval.
- **Errors:** `InvalidInput` when `k` is NaN or negative, or `nu` is NaN or not positive. Correct the numbers.
- **Example:**

```rust
use ricemath_gum::coverage_probability;
println!("{}", coverage_probability(2.0_f64, 10.0)?);
Ok(())
```

Printed result:

```text
0.9266119652292596
```

- **Method:** It is one minus twice the lower tail of the Student t (or normal) distribution at minus `k`.

### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.
- **Call:**

```rust,ignore
pub fn uncertainty_budget<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    u: &[T],
    nu: &[T],
    r: Option<&[T]>,
    p: T,
    work: &mut [Dual<T>],
    c: &mut [T],
) -> Result<Budget<T>, Error>
```

- **Inputs:**

- `model`: type `&M` where `M: Model<T>`; unit n/a; Your model. Limits: See `sensitivity_coefficients`.
- `x`: type `&[T]`; unit `X_i`; Input estimates. Limits: Finite; at least one value.
- `u`: type `&[T]`; unit `X_i`; Standard uncertainties. Limits: Finite, not negative; same length as `x`.
- `nu`: type `&[T]`; unit 1; Degrees of freedom of each input. Limits: Positive; infinity is allowed; same length as `x`.
- `r`: type `Option<&[T]>`; unit 1; Correlation matrix, or `None`. Limits: n times n; all `nu` must be infinite when you give it.
- `p`: type `T`; unit 1; Coverage probability. Limits: Finite; strictly between 0 and 1.
- `work`: type `&mut [Dual<T>]`; unit n/a; Work list. Limits: Same length as `x`.
- `c`: type `&mut [T]`; unit `Y/X_i`; The function writes the sensitivities here. Limits: Same length as `x`.

- **Result:** `Budget<T>`. Fields:
  - `y`: the model estimate, in `Y`.
  - `combined_standard_uncertainty`: in `Y`.
  - `effective_degrees_of_freedom`: no unit; positive infinity when the input uncertainties are exact.
  - `coverage_factor`: no unit.
  - `expanded_uncertainty`: the coverage factor times the combined standard uncertainty, in `Y`.
- **Errors:** `InvalidInput` when a list is empty or has the wrong length, a value is not valid, `p` is outside (0, 1), or you give `r` and a `nu` is finite. Correct the arguments. `NoValue` when the model gives a value that is not finite, or the variance is negative.
- **Example:**

```rust
use ricemath_gum::{Dual, Model, Scalar, uncertainty_budget};
struct Product;
impl Model<f64> for Product {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1]
    }
}
let x = [2.0_f64, 3.0];
let u = [0.1, 0.2];
let nu = [f64::INFINITY; 2]; // The standard uncertainties are exact.
let mut work = [Dual::constant(0.0); 2];
let mut c = [0.0; 2];
let b = uncertainty_budget(
    &Product,
    &x,
    &u,
    &nu,
    None,
    0.95,
    &mut work,
    &mut c,
)?;
println!("{b:?}");
Ok(())
```

Printed result:

```text
Budget { y: 6.0, combined_standard_uncertainty: 0.5, effective_degrees_of_freedom: inf, coverage_factor: 1.9599639845400538, expanded_uncertainty: 0.9799819922700269 }
```

- **Method:** It finds the sensitivities with dual numbers, combines the uncertainties, finds the effective degrees of freedom and multiplies by the coverage factor (JCGM 100).

### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.
- **Call:**

```rust,ignore
pub fn uniform_open<T: Float>(bits: u64) -> T
```

- **Inputs:**

- `bits`: type `u64`; unit 1; 64 random bits. Limits: Any value.

- **Result:** `T`, no unit. A number strictly between 0 and 1.
- **Errors:** None. This function never fails and does not return a `Result`.
- **Example:**

```rust
use ricemath_gum::uniform_open;
println!(
    "{} {}",
    uniform_open::<f64>(0),
    uniform_open::<f64>(u64::MAX)
);
Ok(())
```

Printed result:

```text
0.00000000000000011102230246251565 0.9999999999999999
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact and never 0 or 1.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.
- **Call:**

```rust,ignore
pub fn sample<T: Float, R: RandomSource>(
    distribution: &Distribution<T>,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `distribution`: type `&Distribution<T>`; unit unit of the quantity; The distribution to draw from. Limits: See the variants below.
- `rng`: type `&mut R` where `R: RandomSource`; unit n/a; Your random source. Limits: Must give good random bits.

- **Result:** `T`, in the unit of the quantity. One random value.
- **Errors:** `InvalidInput` when a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, or the degrees of freedom are not positive. Correct the distribution. `NoConvergence` when a gamma draw does not converge.
- **Types that this function uses:**
  - `RandomSource`: a trait with one method, `fn next_u64(&mut self) -> u64`. It gives 64 random bits. The crate has no random generator of its own.
  - `Distribution<T>`: an enum with these variants and fields:
    - `Normal { mean, standard_deviation }`
    - `Rectangular { lower, upper }`
    - `Triangular { lower, mode, upper }`
    - `Arcsine { lower, upper }`
    - `StudentT { mean, scale, degrees_of_freedom }`
- **Example:**

```rust
use ricemath_gum::{Distribution, RandomSource, sample};
// A simple stream of numbers for the demonstration.
struct Counter(u64);
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let distribution = Distribution::Normal {
    mean: 10.0_f64,
    standard_deviation: 0.5,
};
// Use a tested random generator for real work.
let mut rng = Counter(0);
println!("{}", sample(&distribution, &mut rng)?);
Ok(())
```

Printed result:

```text
10.042883713779718
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.
- **Call:**

```rust,ignore
pub fn mc_summary<T: Float>(
    values: &mut [T],
    p: T,
) -> Result<McSummary<T>, Error>
```

- **Inputs:**

- `values`: type `&mut [T]`; unit `Y`; The model values of all trials. Limits: Finite; enough values for `p`; the function sorts them in place.
- `p`: type `T`; unit 1; Coverage probability. Limits: Finite; strictly between 0 and 1.

- **Result:** `McSummary<T>`, all fields in `Y`:
  - `mean`: the mean of the values.
  - `standard_uncertainty`: the standard deviation of the values.
  - `symmetric_low`, `symmetric_high`: the ends of the symmetric coverage interval.
  - `shortest_low`, `shortest_high`: the ends of the shortest coverage interval.
- **Errors:** `InvalidInput` when a value is not finite, `p` is outside (0, 1), or the list is too short for `p`. Give more values or a smaller `p`.
- **Example:**

```rust
use ricemath_gum::mc_summary;
let mut values = [
    9.8_f64, 10.1, 10.0, 9.9, 10.3, 10.2, 9.7, 10.0, 10.1, 9.9, 10.4,
    9.6, 10.0, 10.2, 9.8,
    10.1, 9.9, 10.0, 10.3, 9.7,
];
let s = mc_summary(&mut values, 0.9)?;
println!("{s:?}");
Ok(())
```

Printed result:

```text
McSummary { mean: 10.0, standard_uncertainty: 0.21764287503300359, symmetric_low: 9.6, symmetric_high: 10.3, shortest_low: 9.6, shortest_high: 10.3 }
```

- **Method:** It sorts the values, finds the mean and the standard deviation, and reads the interval ends from the sorted list (JCGM 101).

### `monte_carlo_fixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.
- **Call:**

```rust,ignore
pub fn monte_carlo_fixed<T: Float, M: Model<T>, R: RandomSource>(
    model: &M,
    inputs: &[Distribution<T>],
    rng: &mut R,
    p: T,
    x: &mut [T],
    values: &mut [T],
) -> Result<McSummary<T>, Error>
```

- **Inputs:**

- `model`: type `&M` where `M: Model<T>`; unit n/a; Your model. Limits: See `sensitivity_coefficients`.
- `inputs`: type `&[Distribution<T>]`; unit `X_i`; One distribution for each input. Limits: At least one; the inputs are independent.
- `rng`: type `&mut R`; unit n/a; Your random source. Limits: See `sample`.
- `p`: type `T`; unit 1; Coverage probability. Limits: Finite; strictly between 0 and 1.
- `x`: type `&mut [T]`; unit `X_i`; Work list. Limits: Same length as `inputs`.
- `values`: type `&mut [T]`; unit `Y`; List for the model values. Limits: Its length is the number of trials.

- **Result:** `McSummary<T>`, in `Y`. The fields are in the section of `mc_summary`.
- **Errors:** `InvalidInput` when `inputs` is empty, a list has the wrong length, `p` is outside (0, 1), a distribution is not valid, or `values` is too short for `p`. Correct the arguments. `NoValue` when the model gives a value that is not finite. `NoConvergence` when a gamma draw does not converge.
- **Example:**

```rust
use ricemath_gum::{
    Distribution, Model, RandomSource, Scalar, monte_carlo_fixed,
};
struct First;
impl Model<f64> for First {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0]
    }
}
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
}];
// Use a tested random generator for real work.
let mut rng = Counter(0);
let mut x = [0.0];
let mut values = [0.0; 1000]; // 1000 trials.
let s = monte_carlo_fixed(
    &First,
    &inputs,
    &mut rng,
    0.95,
    &mut x,
    &mut values,
)?;
println!("{s:?}");
Ok(())
```

Printed result:

```text
McSummary { mean: 0.5000113693223714, standard_uncertainty: 0.28879220886089857, symmetric_low: 0.025124993703207532, symmetric_high: 0.9744219024430077, shortest_low: 0.000733137435857345, shortest_high: 0.9500300461756576 }
```

- **Method:** It draws each input, runs the model and summarises all values with `mc_summary` (JCGM 101).

### `monte_carlo_adaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.
- **Call:**

```rust,ignore
pub fn monte_carlo_adaptive<T: Float, M: Model<T>, R: RandomSource>(
    model: &M,
    inputs: &[Distribution<T>],
    rng: &mut R,
    p: T,
    significant_digits: u32,
    x: &mut [T],
    values: &mut [T],
) -> Result<McResult<T>, Error>
```

- **Inputs:**

- `model`: type `&M` where `M: Model<T>`; unit n/a; Your model. Limits: See `sensitivity_coefficients`.
- `inputs`: type `&[Distribution<T>]`; unit `X_i`; One distribution for each input. Limits: At least one; the inputs are independent.
- `rng`: type `&mut R`; unit n/a; Your random source. Limits: See `sample`.
- `p`: type `T`; unit 1; Coverage probability. Limits: Finite; strictly between 0 and 1.
- `significant_digits`: type `u32`; unit 1; How many digits must be stable. Limits: From 1 to 15.
- `x`: type `&mut [T]`; unit `X_i`; Work list. Limits: Same length as `inputs`.
- `values`: type `&mut [T]`; unit `Y`; List for the model values. Limits: Its length is the most trials the run can make.

- **Result:** `McResult<T>`. Fields:
  - `summary`: an `McSummary<T>`, in `Y`.
  - `trials`: the number of trials that the run made.
  - `batches`: the number of batches.
  - `numerical_tolerance`: the numerical tolerance, in `Y`.
- **Errors:** `InvalidInput` when `inputs` is empty, a list has the wrong length, `p` is outside (0, 1), `significant_digits` is outside 1 to 15, or a distribution is not valid. Correct the arguments. `NoValue` when the model gives a value that is not finite. `NoConvergence` when `values` is too short to reach a stable answer. Give a longer `values` list or fewer digits.
- **Example:**

```rust
use ricemath_gum::{
    Distribution, Model, RandomSource, Scalar, monte_carlo_adaptive,
};
struct First;
impl Model<f64> for First {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0]
    }
}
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
}];
// Use a tested random generator for real work.
let mut rng = Counter(0);
let mut x = [0.0];
let mut values = vec![0.0; 50_000]; // At most 50 000 trials.
let r = monte_carlo_adaptive(
    &First,
    &inputs,
    &mut rng,
    0.95,
    1,
    &mut x,
    &mut values,
)?;
println!("{r:?}");
Ok(())
```

Printed result:

```text
McResult { summary: McSummary { mean: 0.500004493323429, standard_uncertainty: 0.28867493364864455, symmetric_low: 0.02505888674185519, symmetric_high: 0.9749819696071528, shortest_low: 0.021846303416353297, shortest_high: 0.9717441356693063 }, trials: 20000, batches: 2, numerical_tolerance: 0.05 }
```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for (JCGM 101).

## Errors

Except for `uniform_open`, functions return `Result<_, Error>`.
The root type `Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`.

- `InvalidInput { name, reason }`: NaN, prohibited infinity, an out-of-domain value or an incorrect slice length. The name identifies the argument or distribution field.
- `NoValue { reason }`: valid inputs give no representable result, a negative propagated variance or a nonfinite model value. Effective degrees of freedom also fail when all contributions are zero.
- `NoConvergence { reason }`: an iterative distribution calculation or gamma sampler reaches its limit, or adaptive Monte Carlo exhausts its buffer before stopping.

Input rules:

- Input estimates and sensitivities must be finite. Standard uncertainties are finite and nonnegative.
- Propagation slices must be nonempty and have matching lengths.
- Correlation matrices are symmetric, have diagonal entries one, and entries in `[-1, 1]`.
- Covariance matrices are symmetric with nonnegative diagonals. Matrices use row-major storage.
- A matrix that produces negative variance can return `NoValue`; these checks do not certify every matrix as positive semidefinite.
- Probability arguments are finite and strictly inside `(0, 1)`.
- Student t functions require finite `nu > 0`; coverage functions accept positive infinity to select normal coverage.
- A coverage factor must be nonnegative; positive infinity gives probability one.
- Sampling parameters must be finite, with nonnegative scale or standard deviation, ordered bounds and an in-range triangular mode.
- Monte Carlo uses independent inputs and requires enough values for the requested coverage probability.
- The adaptive procedure accepts significant digits from 1 to 15.

See [spec/](https://github.com/ricemath/ricemath-gum/blob/main/spec/) and each function's rustdoc for complete argument and error rules.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Select the type with a suffix such as `3.0_f64` or `3.0_f32`.
Write a model one time with the root traits `Model<T>` and `Scalar<T>`. The crate evaluates it with values, dual numbers and jets.

Each function `name` takes `f64`. For `f32`, call the same function with `f32` values: it rounds one time, at the end of the calculation. A `name_u` form takes measured numbers and gives the value with its standard deviation (module `uncertain_rest`, `Measured` of the crate `ricemath-core`); the list gives the reason for each missing form. A `name_ratio` form takes integers and exact ratios such as `(1, 3)`. When the list gives a formula of `+ - * /` and whole powers, the ratio result is exact and is a `Fraction`; otherwise it is the `f64` result. A 64-bit integer that `f64` cannot hold (above 2^53) is an error.

Examples, with their output:

- `normal_cdf(1.0_f64)` gives `Ok(0.841344746068543)`.
- `normal_cdf(1.0_f32)` gives `Ok(0.8413447)`.
- `normal_cdf_ratio((1, 3))` gives `Ok(0.6305586598182363)`.
- `z_score_ratio(7_i32, 1_u32, 4_i64)` gives `Ok(Fraction { num: 3, den: 2 })`, which is exact.

The list of all forms is in `docs/number-forms.tsv`.

## Accuracy

The crate was compared with reference values from independent tools.
[The validation report](https://github.com/ricemath/ricemath-gum/blob/main/docs/validation-report.json) records the reference rows, error rows, independent comparison counts and largest measured error for each documented function in both `f64` and `f32`.

- Reference values come from mpmath at high precision and from exact symbolic derivatives of the test models. A second independent calculation checks them where the specs say so.
- Many rows are also compared with numpy and scipy values; the exact counts are in the report.
- Other tests check properties such as symmetry, scale, round trips and seeded replay.
- Each entry reports its largest measured error in units of machine epsilon times the scale of the row. It is not a relative error. Each row sets its own bound.
- Monte Carlo functions use statistical absolute bounds. Their reported error of zero does not mean zero error.
- The tests have no comparison with the worked examples of JCGM, and no speed measurement.

## Sources

The methods come from published standards and papers. The code was written new from the mathematics.

- Propagation of uncertainty, coverage factors and budgets: JCGM 100:2008 (the GUM).
- Propagation of distributions, coverage intervals and the adaptive procedure: JCGM 101:2008 (GUM Supplement 1).
- Effective degrees of freedom: Welch (1947) and Satterthwaite (1946).
- Normal and gamma sampling: Box and Muller (1958), Marsaglia and Tsang (2000).
- Test values: mpmath, sympy, numpy and scipy. No package code was read.

[PROVENANCE.md](https://github.com/ricemath/ricemath-gum/blob/main/PROVENANCE.md) gives the details, including which source text was read. Third-party notices are in [NOTICE](https://github.com/ricemath/ricemath-gum/blob/main/NOTICE).
Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-gum/blob/main/Cargo.toml).

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md) has all releases.

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `type_b_rectangular_batch`, `type_b_triangular_batch`, `type_b_arcsine_batch` and `type_b_degrees_of_freedom_batch` take a slice and write a slice of results. Each lane has the same bits as the plain function. `batch_kernel` gives the name of the kernel. Errors are of the type `BatchError`.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-08)

- Second release of the crate `ricemath-gum` on crates.io.
- The functions and results are the same as in 0.1.0.

### Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-gum` on crates.io.

- Measurement models use `Float`, `Scalar` and `Model`, for `f64` and `f32`. The only dependency is `libm`. The crate allocates nothing, has no unsafe code and works without the standard library (`no_std`, with the default `std` feature off).
- First-order propagation: `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`.
- Model derivatives: `sensitivity_coefficients` with dual numbers, `mixed_derivatives` with jets, and `second_order_standard_uncertainty` for independent normal inputs.
- Degrees of freedom: `effective_degrees_of_freedom`, `type_b_degrees_of_freedom`.
- Distributions: `normal_cdf`, `normal_quantile`, `student_t_cdf`, `student_t_quantile`.
- Coverage and budgets: `coverage_factor`, `expanded_uncertainty`, `coverage_probability`, `uncertainty_budget`.
- Sampling and Monte Carlo: `uniform_open`, `sample`, `mc_summary`, `monte_carlo_fixed`, `monte_carlo_adaptive`. You give the random source and the work lists.
- All 21 functions and their public types are available at the crate root.
- A [validation report](https://github.com/ricemath/ricemath-gum/blob/main/docs/validation-report.json) shows that each of the 21 functions gives the expected results in both float types.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

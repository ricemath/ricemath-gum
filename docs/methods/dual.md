# Methods of src/dual.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## sensitivity_coefficients

Calculates the model value `y = f(x)` and the sensitivity coefficients `c_i = df/dx_i` (model output unit per input
unit). Derivation: a dual number `a + b e` with `e^2 = 0` carries a value and a derivative; the rules
`(a + b e) + (c + d e)`, `(a + b e)(c + d e) = ac + (ad + bc) e` and the quotient rule keep `f(a + b e) = f(a) + f'(a) b e`, so
one evaluation of the model on duals gives the derivative exactly (no step size, no truncation error). Steps: check `x` (not
empty, finite), `work` and `c` (length of `x`); for each input `i` set the slot `j` to the dual `(x_j, 1)` when `j = i` and
`(x_j, 0)` otherwise, evaluate the model, store the derivative in `c[i]`, and keep the value `y` (checked finite). One model
evaluation for each input. Errors: `InvalidInput` (names `x`, `work`, `c`); `NoValue` when a value or coefficient is not finite.

Source: JCGM 100:2008, 5.1.3, eq. (11b) and note 1, p. 19 (read directly). Equation (11b) defines partial derivatives. The code evaluates them with dual numbers, rather than the finite changes of note 2; this preserves the same derivative definition.

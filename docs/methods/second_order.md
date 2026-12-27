# Methods of src/second_order.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## second_order_standard_uncertainty

Calculates the combined standard uncertainty with second-order terms for independent normal inputs:
`u_c^2 = sum_i c_i^2 u_i^2 + sum_i sum_j [ (d_ij^2 / 2) + d_i d_ijj ] u_i^2 u_j^2`, where `c_i = d_i` is the first derivative,
`d_ij` the mixed second derivative and `d_ijj` the third derivative `d^3 f / (dx_i dx_j^2)`, all from `mixed_derivatives`
(jets of truncated Taylor series). Steps: check `x`, `u` (finite, at least 0) and `work`; for each pair `(i, j)` call
`mixed_derivatives` and add the second-order term; add the first-order sum; `NoValue` when the total is negative;
return the root. Errors: `InvalidInput`, `NoValue`.

Source: JCGM 100:2008, 5.1.2, note following eq. (10), p. 19 (read directly).

# Choose a measurement uncertainty function

Find Rust functions for GUM measurement uncertainty, Welch-Satterthwaite degrees of freedom, coverage intervals and Monte Carlo propagation; uncertainties keep the measured quantity unit.

## What you can compute

This list follows the task groups and order in the [README](../../README.md).

- [Combine standard uncertainties with correlation or covariance](combine-standard-uncertainties.md): compute first-order propagation from sensitivities and standard uncertainties.
- [Compute sensitivity coefficients and second-order uncertainty](sensitivity-coefficients-and-second-order-uncertainty.md): differentiate a model with dual numbers and jets, and include second-order terms for independent normal inputs.
- [Compute effective degrees of freedom](welch-satterthwaite-degrees-of-freedom.md): apply Welch-Satterthwaite or evaluate Type B degrees of freedom.
- [Compute normal and Student t probabilities and quantiles](normal-and-student-t-quantiles.md): evaluate standard distribution CDFs and inverse CDFs.
- [Compute coverage factors and expanded uncertainty](coverage-factors-and-expanded-uncertainty.md): select symmetric t or normal coverage and expand a standard uncertainty.
- [Compute a complete uncertainty budget](measurement-uncertainty-budget.md): obtain the estimate, sensitivities, combined uncertainty, degrees of freedom, factor and expanded uncertainty together.
- [Propagate input distributions with Monte Carlo](monte-carlo-uncertainty-propagation.md): sample inputs, run fixed or adaptive trials, and summarize equal-tail and shortest intervals.

## Which function do I need?

| Question or synonym | Public function | Guide |
|---|---|---|
| How do I combine standard uncertainties or use root-sum-of-squares? | `combined_standard_uncertainty` | [Combine uncertainties](combine-standard-uncertainties.md) |
| How do I include correlation or a covariance matrix? | `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance` | [Correlated propagation](combine-standard-uncertainties.md) |
| How do I get sensitivity coefficients, partial derivatives or automatic differentiation? | `sensitivity_coefficients`, `mixed_derivatives` | [Dual numbers and jets](sensitivity-coefficients-and-second-order-uncertainty.md) |
| How do I include nonlinear, second-order terms for independent normal inputs? | `second_order_standard_uncertainty` | [Second-order uncertainty](sensitivity-coefficients-and-second-order-uncertainty.md) |
| What are effective degrees of freedom or Type B degrees of freedom? | `effective_degrees_of_freedom`, `type_b_degrees_of_freedom` | [Welch-Satterthwaite](welch-satterthwaite-degrees-of-freedom.md) |
| How do I compute a Gaussian or Student t CDF, quantile, percentile or inverse CDF? | `normal_cdf`, `normal_quantile`, `student_t_cdf`, `student_t_quantile` | [Distribution probabilities](normal-and-student-t-quantiles.md) |
| What coverage factor k or expanded uncertainty U gives central probability p? | `coverage_factor`, `expanded_uncertainty`, `coverage_probability` | [Coverage factors](coverage-factors-and-expanded-uncertainty.md) |
| How do I compute a complete GUM uncertainty budget in one call? | `uncertainty_budget` | [Measurement budget](measurement-uncertainty-budget.md) |
| How do I generate normal, uniform/rectangular, triangular, arcsine or t samples? | `sample`, `uniform_open` | [Monte Carlo sampling](monte-carlo-uncertainty-propagation.md) |
| How do I propagate distributions with a fixed trial count or adaptive stopping? | `monte_carlo_fixed`, `monte_carlo_adaptive` | [Monte Carlo propagation](monte-carlo-uncertainty-propagation.md) |
| How do I summarize existing model values into a mean, standard uncertainty, equal-tail or shortest interval? | `mc_summary` | [Monte Carlo summaries](monte-carlo-uncertainty-propagation.md) |

Input units and ranges, error handling, measured validation results and method limits are on each page. Install from the [README](../../README.md); check the [validation report](../validation-report.json) and [scope and limits](../../PLAN.md).

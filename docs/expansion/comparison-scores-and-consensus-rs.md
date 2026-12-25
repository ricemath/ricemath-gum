# Comparison scores and consensus values (Rust)

Row `GUM-COMPARISON-SCORES-AND-CONSENSUS-RS`. Module `src/comparison.rs`, spec `spec/comparison.yaml` and
`spec/en_number.yaml`, tests `tests/comparison.rs`, generator `tools/oracle/gen_comparison.py`, data
`tests/data/comparison.tsv`. Later tasks for the other languages read the signatures below.

## Signatures

```text
en_number<T: Float>(x, expanded_u_x, x_ref, expanded_u_ref) -> Result<T, Error>
zeta_score<T: Float>(x, u_x, x_ref, u_ref) -> Result<T, Error>
z_score<T: Float>(x, assigned, sigma_pt) -> Result<T, Error>
z_prime_score<T: Float>(x, assigned, sigma_pt, u_assigned) -> Result<T, Error>
score_class<T: Float>(score, kind: ScoreKind) -> Result<ScoreClass, Error>   // En | Zeta | Z | ZPrime
degree_of_equivalence<T: Float>(x, u_x, x_ref, u_ref, covariance) -> Result<(T, T, T), Error>   // d, u_d, 2 u_d
pairwise_degree_of_equivalence<T: Float>(x_i, u_i, x_j, u_j) -> Result<(T, T, T), Error>
degree_of_equivalence_to_weighted_mean<T: Float>(values: &[T], uncertainties: &[T], i: usize) -> Result<(T, T, T), Error>
consistency_chi_square<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(T, usize, T), Error>   // chi2, dof, p
consensus_dersimonian_laird<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(T, T, T), Error>   // mean, u_mean, tau2
consensus_mandel_paule<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(T, T, T), Error>
```

Constants: `EN_LIMIT` = 1, `SCORE_WARNING_LIMIT` = 2, `SCORE_ACTION_LIMIT` = 3 (the usual limits, not read
from the standards). No function allocates; no function needs a work buffer (the sums are recomputed).

## Notes on the draft and the expansion note

- Draft `docs/sverif/proposed/en_number.yaml` (`en_number`): same job and same meaning as `en_score` of the
  task text (expanded uncertainties). ONE function is built, with the name and argument order of the draft:
  `en_number`. The draft moved to `spec/en_number.yaml` (module `comparison`, status implemented). The task name
  `en_score` stands for `en_number`; there is no `en_score` function.
- `consensus_mean_birge` (expansion note, candidate 15): not built. No draft file exists for it and the task
  text does not define it (the Birge-ratio rule of `u_mean` is not given, and the text says to build it only when
  it is the weighted mean with the Birge ratio). The two estimators of this task are built under their own names.

## Accuracy (measured)

All 469 reference rows of `tests/data/comparison.tsv` (f64) agree with the exact fractions or mpmath (60 digits)
within 1e-12 relative: scores, degrees of equivalence, chi-square, DerSimonian-Laird, Mandel-Paule (60 cases,
n = 2 to 30). The defining equations hold: `|F(tau2)| < 1e-10 (n - 1)` for Mandel-Paule and
`Q = (n - 1) + tau2 (S1 - S2/S1)` for DerSimonian-Laird. `f32` is checked for En and zeta at 1e-4 relative.

## Sources

ISO 13528, ISO/IEC 17043: not read (score formulas and limits are the forms in common use, from memory).
DerSimonian and Laird (1986), Paule and Mandel (1982): not read; `read: via` this task, which gives the defining
equations. The weighted-mean degree of equivalence (`u_d^2 = u_i^2 - u_ref^2`) is derived in the task text.

## Left out, with the reason

- `_u` and `_propagate` forms, and extra `_f32` functions: every function is generic over `f32` and `f64`. The
  scores and degrees of equivalence already take uncertainties as inputs; a first-order rule for the uncertainty of
  a score would need the covariance of the inputs, which the task does not define. The consensus estimators have no
  useful first-order rule (tau2 is a root and a moment estimate).
- The uncertainty of `tau2` in `u_mean`: not included (documented limit: too small for under about 6 laboratories).
- `capi/` and the language folders: later tasks.
- `consistency_chi_square` computes `p` by finite sums for whole degrees of freedom (cost grows with n); the crate
  has no general incomplete-gamma function, and no dependency was added.

## Languages (row GUM-CONFORMITY-AND-COMPARISON-C-BINDINGS)

These languages have the functions of this note and of the conformity note now: Rust, Go, Ada, JavaScript (WebAssembly), the Excel add-in, Go, Ada, JavaScript (WebAssembly), the Excel add-in, C (`capi/`), Python, Fortran, C#, Java and R.
Not yet: Perl (a pure Perl port), MATLAB and Octave, COBOL and the Excel XLL.

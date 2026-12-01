# tools/oracle

Python tools that make the fixtures. They need mpmath, sympy, numpy and scipy (the system Python of the
seed machine has them: mpmath 1.3.0, sympy 1.14.0, numpy 2.3.5, scipy 1.16.3). The gate does not run them;
it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the closed forms in mpmath at 60 digits, `betainc` and `erfc` for the distributions, sympy derivatives of the models) and route S (exact fractions, quadrature of the densities, the inverse error function, closed forms of the t quantile, `mpmath.diff`). |
| `models.py` | The ten test models, written once for sympy, mpmath and numpy complex numbers. The same models are in `tests/common/models.rs`. |
| `sampling.py` | SplitMix64 (the random source of the fixtures, also in `tests/common/rng.rs`) and the sampling methods of `src/sampling.rs` in mpmath (exact decisions) and in numpy float64 and float32 (route X and the decision check). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of `combine` and `welch`. It sets the tolerance factor `k` of those rows. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales, the tolerance factors and the Monte Carlo cases. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, or when a row cannot be computed. |

Run from the repository root (about 2 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of a file of this directory changes its sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Function rows do not run it and do not edit this directory.

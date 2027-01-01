# Independent-check follow-ups (recheck 5)

Open, grade B:

1. D6 expanded inventory: audit the Perl, MATLAB, Excel and XLL items; attach missing
   contracts and examples; run the language tests for each. Files: perl/, matlab/, excel/,
   excel-xll/, docs/sverif/.
2. D7.7 / F4: the factory must run `tools/gate.sh` on the head and see exit 0 with last line
   `GATE GREEN`. The MATLAB package test temporary-directory rule is part of this gate run.

Limits (not follow-up rows; they need sources that may not be used here):

- D1.27: upstream API inventories and JCGM source texts are absent.
- D7.3: no independent X result for `uniform_open`, `mc_summary`, `monte_carlo_fixed`,
  `monte_carlo_adaptive`, `mixed_derivatives`, `uncertainty_budget`,
  `monte_carlo_fixed_correlated` (reasons in `docs/sverif/report.md`).
- Excel runtime assertions need Excel.

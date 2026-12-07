p = "docs/sverif/report.md"
s = open(p).read()
new = {
    "D2.10": "| D2.10 | yes | tests/sverif.rs fresh_stochastic_f32/f64: exact word mappings, direct transforms and independent Student-t CDF rank bounds |",
    "D2.12": "| D2.12 | yes | tests/sverif.rs fresh_stochastic_f32/f64: all fixed/adaptive summary fields, exact adaptive stop/count/tolerance and untouched tail |",
    "D2.19": "| D2.19 | yes | tests/sverif.rs fresh_stochastic_f32/f64: seeded correlated MC with positive/negative covariance and singular/constant cases |",
    "D2.20": "| D2.20 | yes | tests/sverif.rs fresh_multivariate_f32/f64: every empirical mean/covariance field and inverse-quadratic first/central/last region ranks |",
}
L = s.split("\n")
for i, l in enumerate(L):
    for k, v in new.items():
        if l.startswith("| " + k + " |"):
            L[i] = v
s = "\n".join(L)
old = "Remaining fresh names (7): `uniform_open`, `sample`, `monte_carlo_fixed`,\n`monte_carlo_adaptive`, `monte_carlo_fixed_correlated`, `mc_multivariate_summary`,\n`mc_coverage_region_factor`. D2.10, D2.12, D2.19 and D2.20 therefore remain open.\nF1 remains open for these and the other outstanding audit/boundary findings."
rep = "The Monte Carlo group (`uniform_open`, `sample`, `monte_carlo_fixed`,\n`monte_carlo_adaptive`, `monte_carlo_fixed_correlated`, `mc_multivariate_summary`,\n`mc_coverage_region_factor`) is replayed by `fresh_stochastic_f32/f64` and\n`fresh_multivariate_f32/f64` against mpmath (raw-word mappings, transforms, Student-t rank bounds,\nfixed/adaptive/correlated summaries, empirical region ranks). All 43 exports now have fresh replay.\nD2.10, D2.12, D2.19 and D2.20 are closed; F1 remains open only for other audit/boundary findings."
assert old in s
s = s.replace(old, rep)
open(p, "w").write(s)

# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` and `sampling.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | exact derivatives of the test models (route O), `tools/oracle/models.py` and `formulas.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms, the complex-step derivative, the float64 sampling mirror) and the float64 and float32 mirror of the methods (tolerance factors) |
| scipy | 1.16.3 | BSD-3-Clause | documentation | route X values only: `scipy.stats.norm` and `scipy.stats.t` (`cdf`, `ppf`); called, source not read |
| JCGM 100:2008 (GUM) | as published | free from the BIPM (cite, no text copied) | text | the law of propagation, Welch-Satterthwaite, coverage factors, the second-order terms; not read for the seed (`read: none`) |
| JCGM 101:2008 (GUM Supplement 1) | as published | free from the BIPM (cite, no text copied) | text | the propagation of distributions, coverage intervals, the adaptive procedure; not read for the seed (`read: none`) |
| Welch (1947); Satterthwaite (1946) | as published | papers (cite) | text | the effective degrees of freedom; not read for the seed (`read: none`) |
| Box and Muller (1958); Marsaglia and Tsang (2000) | as published | papers (cite) | text | the normal and gamma sampling methods; not read for the seed (`read: none`) |
<!-- parts -->

The Rust code is written new from the mathematics. The stable forms of the methods (each term divided by
the largest term before it is squared, the rule for a slightly negative quadratic form, the scaled
Welch-Satterthwaite form, the lower-tail forms of the normal and t distributions with `erfc`, `ln_1p` and
the asymptotic series of the beta function, the quantile in the smaller tail, the exact `uniform_open`)
were derived in the seed session and checked against the oracle. The coefficients of the asymptotic series
of `ln(Gamma(a + 1/2) / Gamma(a))` in `src/student_t.rs` were checked against mpmath at 60 digits.

The oracle environment `ricemath-oracles` of the owner's machine (owner approval 2026-11-30) was not used:
none of its packages has an independent GUM or JCGM 101 function, and its scipy gives the same route X as
the system scipy. All fixture values come from the system Python of the seed machine (the versions above).
No code of a package of that environment was read.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library or of
Numerical Recipes, and did not read the source of scipy or of the Python package `uncertainties`, while
writing this repository. No package source code was downloaded for the seed.
The JCGM working copy recorded below was supplied later.

## Citations

Each citation has a source, a locator and a `read` value (`direct`, `via` or `none`). `none` means that no
source text was read, so no page or equation is named.

| Source | What it gives | Locator | Read |
|---|---|---|---|
| JCGM 100:2008, *Evaluation of measurement data: Guide to the expression of uncertainty in measurement (GUM)* | propagation, budgets and coverage | 5.1.2-5.2.2, pp. 19-21; 6.2.1, p. 23; G.3.2-G.4.3, pp. 72-74; G.6.4, p. 76 | direct |
| JCGM 101:2008, *Supplement 1 to the GUM: Propagation of distributions using a Monte Carlo method* | distributions, intervals and the stated adaptive procedure | missing | none |
| Welch (1947) and Satterthwaite (1946) | effective degrees of freedom | missing | none |
| Box and Muller (1958), Marsaglia and Tsang (2000) | normal and gamma sampling methods | missing | none |
| Normal and t distribution formulas, including the regularized incomplete beta function | probabilities and quantiles | missing in the specs | none |
| mpmath 1.3.0, sympy 1.14.0, numpy 2.3.5, scipy 1.16.3 | test values and symbolic derivatives; no package source code was read | missing in the specs | none |

See `NOTICE` for third-party notices.

## Local working copy

| Address | Supplied | SHA-256 | Working path |
|---|---|---|---|
| https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf | 2026-12-26 | 41bbf068fbc0d7986c98691b2d1af6680cb3044f6a1a89b3560933ed9ef9626c | not kept: docs/sources/jcgm/JCGM_100_2008_E.pdf |

Read directly on 2026-12-27: the JCGM 100:2008 working copy named above, SHA-256
`41bbf068fbc0d7986c98691b2d1af6680cb3044f6a1a89b3560933ed9ef9626c`.
The source URL and supply date are in the row above; the PDF is not committed.
Locators use printed pages (PDF page = printed page + 12 for the cited body pages).
Read sections 4.3.7-4.3.9, 5.1.2-5.2.2, 6.2, C.2.14, F.2.3.3,
G.1.4-G.3.4, G.4.1-G.4.3, G.6.4 and H.1.3.4
for the formulas and limitations recorded in `docs/bibliography/functions.toml`.

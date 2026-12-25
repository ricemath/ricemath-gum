Plan: build src/comparison.rs (scores, degrees of equivalence, chi2 consistency, DL and Mandel-Paule), no alloc.
Generator tools/oracle/gen_comparison.py writes tests/data/comparison.tsv (mpmath/fractions); tests/comparison.rs replays it.
Spec spec/comparison.yaml, add module to tools/check_specs.py MODULES, docs, CHANGELOG. en_number.yaml draft = en_score (different name: kept both? see note in docs/expansion).

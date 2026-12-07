# GUM-SVERIF-4-RECHECK-3 worker notes (demand-659fd1cb)
Prior attempt changed only data files; report.md and followups.md were not updated (review finding).
Plan: run sverif tests (incl. ignored), recheck open findings, update report.md findings/table and last
SVERIF line, rewrite followups.md with R4 rows (or grade A line), run gate with local tmp/cache.
- reverted gate-side header changes in tests/data and fresh_points.tsv (out of scope); running sverif tests
- sverif 33 passed 0 ignored; fresh_points --check-duplicates ok with mpmath 1.3.0; next: write report recheck 4 section and followups
- 2026-12-07T09:08:38Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-659fd1cbd1524771a09bdcf59d2bfab3.md, tests/data/mc_correlated.tsv, tests/data/mc_correlated_f32.tsv, tests/sverif/generated/fresh_points.tsv.
- 2026-12-07T09:09:39Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-659fd1cbd1524771a09bdcf59d2bfab3.md, tests/data/mc_correlated.tsv, tests/data/mc_correlated_f32.tsv, tests/sverif/generated/fresh_points.tsv.
- 2026-12-07T09:10:39Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-659fd1cbd1524771a09bdcf59d2bfab3.md, tests/data/mc_correlated.tsv, tests/data/mc_correlated_f32.tsv, tests/sverif/generated/fresh_points.tsv.
- 2026-12-07T09:11:40Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-659fd1cbd1524771a09bdcf59d2bfab3.md, tests/data/mc_correlated.tsv, tests/data/mc_correlated_f32.tsv, tests/sverif/generated/fresh_points.tsv.
- 2026-12-07T09:12:41Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-659fd1cbd1524771a09bdcf59d2bfab3.md, tests/data/mc_correlated.tsv, tests/data/mc_correlated_f32.tsv, tests/sverif/generated/fresh_points.tsv.

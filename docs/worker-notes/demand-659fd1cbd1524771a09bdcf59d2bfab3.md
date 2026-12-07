# GUM-SVERIF-4-RECHECK-3 worker notes (demand-659fd1cb)
Prior attempt changed only data files; report.md and followups.md were not updated (review finding).
Plan: run sverif tests (incl. ignored), recheck open findings, update report.md findings/table and last
SVERIF line, rewrite followups.md with R4 rows (or grade A line), run gate with local tmp/cache.
- reverted gate-side header changes in tests/data and fresh_points.tsv (out of scope); running sverif tests
- sverif 33 passed 0 ignored; fresh_points --check-duplicates ok with mpmath 1.3.0; next: write report recheck 4 section and followups

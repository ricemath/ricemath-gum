Plan: inspect cobol/, add 13 missing functions, gate step, user page. Start Thu Dec 24 08:34:00 PM UTC 2026
t0 inspected cobol; writing cobol/test/check_more.cob for 5 non-callback fns (fixtures multivariate, gum_validation, mc_multivariate), then gate step, README, docs; callbacks via C helper if time
check_more.cob passes (5 fns: output_covariance, output_correlation, gum_validation, mc_multivariate_summary, mc_coverage_region_factor); also fixed over-long line in check.cob. next: gate step, README, docs, callbacks
gate step, README, Languages line done; next: Taylor callbacks (C helper models)
final: sens test done; 7 callback fns not done; gate cannot be fully run here

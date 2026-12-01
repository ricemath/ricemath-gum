# GUM-MC-SUMMARY revision 2

Review failed because `tools/gate.sh` exits 1. The diff points at `usize::try_from(zero_based)` and `values.get(offset).copied()` in `src/summary.rs`.

Plan: read the module doc, the current implementation, and the lint that rejects that offset conversion. Fix only `src/summary.rs` (and tests or spec if the gate requires it). Then rerun the summary tests and `tools/gate.sh`.

The interval ends stay exact values of the sorted slice. Mean and standard uncertainty stay on the compensated-sum method of the module doc.
- 2026-12-01T07:39:30Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-1b89fb18ddcb431b829798dd99fcd4f0.md, spec/sampling.yaml, src/sampling.rs, src/summary.rs, tests/sampling.rs.

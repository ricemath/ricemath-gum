# GUM-MC-SUMMARY revision 2

Review failed because `tools/gate.sh` exits 1. The diff points at `usize::try_from(zero_based)` and `values.get(offset).copied()` in `src/summary.rs`.

Plan: read the module doc, the current implementation, and the lint that rejects that offset conversion. Fix only `src/summary.rs` (and tests or spec if the gate requires it). Then rerun the summary tests and `tools/gate.sh`.

The interval ends stay exact values of the sorted slice. Mean and standard uncertainty stay on the compensated-sum method of the module doc.

Tried `cargo fmt --check`: two lines in `src/summary.rs` were over the width (`at`'s `usize::try_from`, and `total_order`). `cargo fmt --all` cleaned them and `--check` is now clean. Next: clippy and `cargo test --test summary`.

Clippy denied `unreadable_literal` on the golden constant in `tests/summary.rs`. Rewrote it as `0.618_033_988_749_894_9` (same value). Re-running clippy and the summary tests.

Clippy is clean. `cargo test --test summary` passed (f64 and f32 replay and route P), the `mc_summary` doctest passed, and the same four tests passed with `--no-default-features`. Next: full `tools/gate.sh`.

`tools/gate.sh` exited 0. Last line is `GATE GREEN`. Replay counts stayed (64, 4, 0) for f64 and f32. No fixture row failed, so no tolerance note was needed. Stop.
- 2026-12-01T07:39:30Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-1b89fb18ddcb431b829798dd99fcd4f0.md, spec/sampling.yaml, src/sampling.rs, src/summary.rs, tests/sampling.rs.

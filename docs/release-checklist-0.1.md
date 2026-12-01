# Release 0.1 checklist for the owner

Version 0.1.0 is prepared but has not been published. Only the owner performs the first publish.
This preparation did not run a publish command or create a tag.

1. Review the open points and decisions below, the README, licences and validation report.
2. Remove `publish = false` from `Cargo.toml` when ready to publish.
3. Run `tools/gate.sh`; require exit status 0 and the final line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` and review the final package contents.
5. Run `cargo publish --dry-run` and review the result.
6. Run `cargo publish` to perform the first publish.
7. Tag the published revision `v0.1.0`.

## Package contents observed during preparation

The preparation gate passed, including host tests, report replay, documentation checks and the
`thumbv7em-none-eabihf` build. Both README examples also compiled and passed.

The following list is the output of `cargo package --offline --locked --list --allow-dirty`.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-84781d4a43a94401941995a985ef582e.md`
- `rust-toolchain.toml`
- `spec/budget.yaml`
- `spec/combine.yaml`
- `spec/coverage.yaml`
- `spec/dual.yaml`
- `spec/jet.yaml`
- `spec/monte_carlo.yaml`
- `spec/normal.yaml`
- `spec/sampling.yaml`
- `spec/second_order.yaml`
- `spec/student_t.yaml`
- `spec/summary.yaml`
- `spec/welch.yaml`
- `src/budget.rs`
- `src/combine.rs`
- `src/coverage.rs`
- `src/dual.rs`
- `src/error.rs`
- `src/float.rs`
- `src/jet.rs`
- `src/lib.rs`
- `src/monte_carlo.rs`
- `src/normal.rs`
- `src/sampling.rs`
- `src/scalar.rs`
- `src/second_order.rs`
- `src/student_t.rs`
- `src/summary.rs`
- `src/welch.rs`
- `tests/budget.rs`
- `tests/combine.rs`
- `tests/common/mod.rs`
- `tests/common/models.rs`
- `tests/common/rng.rs`
- `tests/coverage.rs`
- `tests/dual.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/jet.rs`
- `tests/models.rs`
- `tests/monte_carlo.rs`
- `tests/normal.rs`
- `tests/replay_guard.rs`
- `tests/sampling.rs`
- `tests/second_order.rs`
- `tests/student_t.rs`
- `tests/summary.rs`
- `tests/validation_report.rs`
- `tests/welch.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
- `tools/oracle/models.py`
- `tools/oracle/sampling.py`


Both `tests/fixtures/` and `tools/` are included, as listed above. The fixtures occupy about 0.2 MB
(534,089 bytes in the working tree). The owner decides whether to retain them in the package.
The list also includes the release checklist and session notes; review these before publishing.
Cargo generates `.cargo_vcs_info.json` and `Cargo.toml.orig` for the package.

## Open points from PLAN.md

The seed's missing implementations are now complete, and the committed report measures the route O
errors against the fixture bounds. These points remain open:

- The factors 64, 128 and 256 for iterative and derivative functions have no independent mirror
  measurement recorded; passing fixture replay is not that measurement.
- The historical float64 Monte Carlo run mentioned in PLAN.md is not committed. Current Rust replay
  tests and the validation report provide the reproducible checks for this release.
- No comparison with the worked examples of JCGM 100 or JCGM 101; those texts were not read in the seed.
- Host `no_std` tests run in the gate. The microcontroller build for `thumbv7em-none-eabihf` runs only
  when its target is installed; confirm that build before claiming target coverage.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but a build with a 1.85
  toolchain has not been recorded.
- No CI workflow file exists; adding one remains an owner step.
- Speed has not been measured.

## Seed decisions the owner can change

PLAN.md lists nine seed decisions. They remain unchanged in this release preparation:

1. Use dual numbers for first derivatives; the independent fixture route uses the complex step.
2. Include second-order terms for uncorrelated normal inputs only, using the stated formula.
3. Use caller-provided Monte Carlo buffers and a 64-bit random-source trait; a full adaptive buffer
   returns `NoConvergence`.
4. Limit Monte Carlo to independent inputs in 0.1; correlated inputs are later work.
5. Use the stated adaptive batches and stopping rule: `m = 10^4 c`, the smallest integer `c` with
   `m (1 - p) >= 100`; stop when twice the standard deviation of the batch means of the estimate,
   standard uncertainty and symmetric interval ends is at most `delta = 10^l / 2`.
   This procedure has not been checked against the text of JCGM 101.
6. Reject a correlation matrix with finite input degrees of freedom in `uncertainty_budget`.
7. Return positive infinity for `type_b_degrees_of_freedom(0)`.
8. Require finite real `nu > 0` in t functions; coverage uses the normal distribution for infinite `nu`.
9. Use one stated sampling method per distribution for deterministic replay: Box-Muller, inverse
   distribution functions and Marsaglia-Tsang gamma for t sampling.

Any owner change to these decisions needs its own implementation and validation; this checklist
changes none of them or the design points.

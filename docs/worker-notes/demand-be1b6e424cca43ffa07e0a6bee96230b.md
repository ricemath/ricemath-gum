I will inspect the gate and its setup to identify missing or mismatched prerequisites.
I will pin the formatter version and strengthen the prerequisite test within workflow files.
I will run focused checks and the project gate, then record the result.
The gate uses perltidy 20260826 locally; setup does not pin it. Setup also misses maturin, Python packaging modules and the PyO3 lockfile fetch. I will add regression checks first.
The new test first failed on the missing perltidy pin. Setup now pins Perl tools and missing Python tools, fetches the PyO3 lockfile, and pins Node. All 78 focused tests pass. The full gate is running.
The expanded prerequisite test derives tool and target requirements from the gate and checks both gate workflows. Mutation checks found shared-provider diagnostic assertions that need adjustment. Ubuntu 24.04 package pins still need verified offline input.
All 139 prerequisite tests now pass in about 6 seconds. Shell syntax checks and Node syntax checks pass. The gate has reached Rust tests. The remaining setup work is verified apt pins for Ubuntu 24.04.
Pinned tools: Rust 1.100.1 with rustfmt and clippy; Node 22.22.1; Go 1.26.11; Perl::Tidy 20260826; Perl::Critic 1.156; Test2::Suite 0.000162; TypeScript 5.9.3; ruff 0.17.6; pytest 9.2.0; miss_hit 0.9.44; maturin 1.16.0; setuptools 78.1.1; wheel 0.46.3; gofumpt 0.8.0; goimports 0.31.0; staticcheck 0.8.2; golangci-lint 2.15.0; eslint 9.39.5; prettier 3.10.2; @types/node 22.20.7; typescript-eslint 8.74.0.
The setup coverage subset passes 61 tests in under one second. The full gate is compiling Rust integration tests. No library or fixture file was changed.
- 2026-12-14T19:13:55Z launcher: no commit for 61 s; 307 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-be1b6e424cca43ffa07e0a6bee96230b.md, tools/gate.sh.

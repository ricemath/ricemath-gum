Inspect gate prerequisites and all missing-tool skip paths.
Add early aggregated checks and regression tests without changing check coverage.
Run focused tests and script checks; the factory owns the full gate run.
Inspected executable and Ada/module skip paths; regression expectations now require aggregated MISSING TOOL diagnostics.
- 2026-12-31T15:37:37Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-db279cfae65148ccb4ba9f3f907f24fd.md.
Added aggregated preflight, required Ada and language tools, and consistent missing-tool failures; running prerequisite regression suite.

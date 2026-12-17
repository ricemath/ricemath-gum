# GUM-LINT-CLEAR-ALL

Clear counted lint exceptions in tools/lint/baseline.txt by fixing the code, and keep an exception only when the lint cannot be satisfied, with a specific reason.

Baseline now: src/float.rs 1 (f64-to-f32 round), excel-xll/tests/harness.c 2 (include of .c), src/lib.rs 1 (simd unsafe_code, required by lint standard R1).

check_lints passes with 4 exceptions. f32::try_from(f64) does not exist on rustc 1.100, so the float.rs cast stays: it is the only rounding conversion and already has a specific reason. src/lib.rs expect(unsafe_code) is required by lint rule R1.
Renamed excel-xll/tests/replay.c and docs.c to .inc and removed the two NOLINT markers. Baseline is now src/float.rs 1 and src/lib.rs 1. check_lints, its self-test, gcc -Werror, clang-tidy and cppcheck on the harness all passed.
tools/gate.sh passed fmt, clippy, lint standard (2 exceptions), C/JS/Python/shell lint, and cargo test including doctests, then the run was killed while compiling the next step. XLL cross build, clang-tidy and cppcheck passed. Wine failed: wineserver cannot mkdir /run/user/1000/wine in this sandbox.
Kept src/float.rs cast (no f64-to-f32 API on rustc 1.100; bits must stay) and src/lib.rs expect(unsafe_code) (lint rule R1). Both already have specific reasons.
- 2026-12-17T15:28:03Z launcher: no commit for 60 s; 219 s elapsed. Files changed so far: docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md.
- 2026-12-17T15:29:11Z launcher: no commit for 60 s; 287 s elapsed. Files changed so far: docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md.
- 2026-12-17T15:30:17Z launcher: no commit for 60 s; 353 s elapsed. Files changed so far: docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md.
- 2026-12-17T15:32:29Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:33:37Z launcher: no commit for 60 s; 553 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:34:44Z launcher: no commit for 63 s; 620 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:36:23Z launcher: no commit for 64 s; 719 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:37:32Z launcher: no commit for 63 s; 788 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:38:36Z launcher: no commit for 63 s; 852 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:39:40Z launcher: no commit for 61 s; 916 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:40:44Z launcher: no commit for 60 s; 980 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:41:49Z launcher: no commit for 62 s; 1045 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.
- 2026-12-17T15:42:55Z launcher: no commit for 60 s; 1111 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md, excel-xll/tests/docs.inc, excel-xll/tests/harness.c, excel-xll/tests/replay.inc, tools/lint/baseline.txt.

Investigate the retained XLL Wine LoadLibrary error 126 using the current implementation.
Keep changes within the XLL files and gate, preserving registration and UDF criteria.
Reproduce the failure, fix its cause, and run the project gate with fresh and kept Wine prefixes.
CodeGraph has no indexed symbols for the named files; inspected the current XLL and gate directly.
Focused reproduction found that the fallback native library list cannot link this toolchain; retrying with cargo native-static-libs as the gate does.
Wine also needs a writable XDG_RUNTIME_DIR in this sandbox; use a task-local runtime directory for validation.
The XLL imports libgcc_s_seh-1.dll through thread-local storage; added -static-libgcc for both Windows artifacts.
Wine 9 is installed, but its server tries to create /run/user/1001/wine outside writable roots; testing an isolated mount view.
Confirmed -static-libgcc removes libgcc_s_seh-1.dll from the XLL import table; only Windows system DLL imports remain.
Focused Wine harness passes: 4 registrations, four UDFs, 0 failures. The isolated mount view permits Wine server setup without changing protected host paths.
Starting the complete project gate with the same isolated mount view; no repository sandbox workaround is added to the gate.
Regression reproduction: the original dynamically linked XLL fails LoadLibrary with error 126 using the same harness and Wine prefix.
Fixed build passes with a fresh Wine prefix in 7.63 seconds and with the kept prefix in 0.04 seconds; each reports four registrations and zero failures.
Full gate has passed fixture/spec checks, Rust clippy, C lint, JavaScript/Python/shell lint and is running Rust tests.
No C API or UDF behavior changes were needed; the fix is confined to Windows link flags in the existing XLL gate block.
- 2026-12-04T12:52:04Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-10febe0ded5441bcac22fddf14127cf4.md, excel/src/functions.ts, excel/tests/lib/fixtures.ts, excel/tests/replay.test.ts, tools/gate.sh, wasm/js/gum.js.
Full gate has passed Rust tests (std and no_std), doctests, documentation, microcontroller builds, C smoke checks and C documentation examples; now checking Go.
Gate stopped at Go staticcheck because its default cache is outside writable roots. Retrying with XDG_CACHE_HOME inside target/xll; no source change is needed.
Gate retry uses only task-local caches and a task-local Wine runtime mount; all original gate steps remain enabled.
Gate retry continues through the original test suite; focused Wine load regression remains verified before and after the link change.
Gate retry reached Go lint with task-local cache and no reported test failures; waiting for the remaining language and XLL steps.
Go staticcheck and golangci-lint report 0 issues; gate continues with Go race tests and remaining wrappers.
Go race tests pass for the Go and cgo packages; cross builds are running. The retained XLL failure has a confirmed minimal fix.
Gate remains active in Go cross builds with no new failure output; preserving the minimal link-only fix.
Go cross builds completed; gate moved to Perl syntax, documentation and lint checks.
Perl syntax, lint and formatting checks pass; Perl fixture replay tests are running without failures so far.
Perl: 277 tests pass. WebAssembly: 3833 fixture rows match native bits. Gate continues through Python and Excel wrappers before XLL.
Python gate suite passes all 106 tests. MATLAB generated-file and lint checks pass; waiting for the remaining gate steps.
Full gate is blocked by existing MATLAB mex_core.c:60 readability-isolate-declaration, outside authorized paths. Running the exact XLL block separately.
Standalone XLL clang-tidy found a size_t include-order diagnostic despite stddef.h being present; moved stddef.h before the Windows ABI header in both C translation units.
Clang AST identifies MinGW corecrt.h as the actual size_t provider; include it directly rather than suppressing misc-include-cleaner.
Direct corecrt.h includes resolve the MinGW size_t lint diagnostics; standalone XLL clang-tidy now exits 0 without suppressions.
Final XLL gate block passes all four steps: cross build with -Werror, clang-tidy, cppcheck, and Wine harness (4 registrations, four UDFs, 0 failures), ending GATE GREEN.
Stopped with the requested XLL fixes complete. Full project gate remains blocked by pre-existing matlab/src/mex_core.c:60 readability-isolate-declaration outside task scope; no protected path was changed.

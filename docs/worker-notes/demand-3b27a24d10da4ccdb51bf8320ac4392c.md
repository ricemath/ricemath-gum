Implement the C API documentation and runnable example within the seven authorized task files.
Read the repository plan and API contracts before writing; preserve existing gate steps and smoke checks.
Verify error-detail layout and behavior, then compare static and shared example output with the document.
Run the intentional expected-output mismatch check and the full gate; record results and timing here for the launcher.
Added the gate comparison before implementation; it failed on the missing example as expected. Added the example, preserved smoke checks while adding detail checks, and made the three narrowly scoped release-document edits. README has “Citations and licence”, so the new section precedes that existing heading.
Focused checks passed: static/shared example output and C smoke detail checks. Deliberately changed one expected number; the new step failed with a diff, then passed after restoring the document. New gate step measured 1.732 seconds (compile both programs, run and compare).
Verified the new step with cc discovery disabled: it prints the exact skip message and reaches GATE GREEN. Full gate is running; no existing gate step was changed.
Full gate caught readability-isolate-declaration and suspicious-memory-comparison in the new C code. Split scalar declarations and replaced struct memcmp with unsigned-byte checks, preserving the all-zero assertion; rerunning the gate.
The second full gate passed all lint stages, including C static analysis and sanitizer smoke checks; workspace tests are now running. Documentation is 205 lines and the C example 58 lines, within the task limits.
Workspace compilation finished and tests continue passing, including README documentation checks. Static analysis now accepts the example and the byte-by-byte detail clearing check; awaiting the remaining Monte Carlo and no_std gate stages.
Workspace tests, C API fixture replay, C API thread checks and all doctests passed. The full gate has reached the host no_std test build; no further implementation changes are pending.

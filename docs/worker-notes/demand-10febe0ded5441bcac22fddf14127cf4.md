Investigate the retained XLL Wine LoadLibrary error 126 using the current implementation.
Keep changes within the XLL files and gate, preserving registration and UDF criteria.
Reproduce the failure, fix its cause, and run the project gate with fresh and kept Wine prefixes.
CodeGraph has no indexed symbols for the named files; inspected the current XLL and gate directly.
Focused reproduction found that the fallback native library list cannot link this toolchain; retrying with cargo native-static-libs as the gate does.
Wine also needs a writable XDG_RUNTIME_DIR in this sandbox; use a task-local runtime directory for validation.

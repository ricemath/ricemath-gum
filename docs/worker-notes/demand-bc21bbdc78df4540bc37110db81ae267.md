Implement the normal CDF and quantile within the assigned module, test, and spec files.
Read the repository plan and mathematical contract before writing code.
Write replay and property tests first and verify that the stub fails to compile.
Use erfc and safeguarded smaller-tail Newton iteration, then run the project gate.
The first focused test run failed on the missing normal functions, as required; implementing erfc and bracketed log-tail Newton next.
Both types now pass all replay rows and route P tests, including symmetry, round trips, monotonicity, and input errors; the full gate is running.
The gate rejected a redundant double comparison for p = 1/2; replaced it with an exact bit comparison and rerunning the gate.
Finished: tools/gate.sh exited 0 with GATE GREEN, including default/no_std tests, doctests, clippy, fixture integrity, and the microcontroller build; only the three assigned implementation files and these required notes were edited.

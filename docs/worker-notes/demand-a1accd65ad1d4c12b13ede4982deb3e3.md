Implement Student t CDF and quantile using the specified beta method.
Add replay and independent property tests before implementation.
Validate focused tests and the project gate; preserve protected files.
Replay tests fail on missing functions as expected; implementation now uses logarithmic beta tails and safeguarded inversion.
Compensated Lentz arithmetic resolves large-nu cancellation; both replay types now pass. Added all independent identities.
Focused replay and property tests pass. First gate stopped on four lints; corrected literals, equality, and midpoint expressions.
Completed: all replay counts and route P identities pass for f64 and f32, including no-default-features. Full tools/gate.sh exits zero with GATE GREEN; protected fixtures and helpers remain unchanged.

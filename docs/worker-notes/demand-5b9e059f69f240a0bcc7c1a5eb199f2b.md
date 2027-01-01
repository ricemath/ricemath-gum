Will inspect the independent verification findings and the existing repairs against the acceptance criteria.
Will close remaining in-repository gaps with focused regression tests and documented evidence.
Will run relevant tests and generator checks only; the factory runs the full gate.
Added the first regression: every historical no/SKIPPED statement must have its own ledger disposition; compiling the focused test now. Existing ledger omits several historical statements.
The ledger regression fails as intended on omitted D3.3. Added a specification-domain matrix for signed zeros, negative values, subnormals, minimum normal and maximum finite values of every retained deterministic argument in both types.
Confirmed a production defect: one-term Welch with the smallest positive degree returned zero instead of that degree. The failing bitwise f32/f64 regression precedes the fallback denominator rescaling; ordinary evaluation order stays unchanged. Expanded the ledger to cover historical D3 omissions.
Added buffer-capacity cases for derivative, budget, contribution, output covariance/correlation, scalar/correlated Monte Carlo and multivariate summary/region APIs. Go reproduces the subnormal defect; the same repair is now in place, with a C-boundary regression added.
The 43-test sverif suite, seven Welch tests and all Go packages pass after the numeric repair. Added member-local contract links and compiling access examples for the audited Rust records, enum variants/fields, traits and constants; checking those links and rustdoc examples next.

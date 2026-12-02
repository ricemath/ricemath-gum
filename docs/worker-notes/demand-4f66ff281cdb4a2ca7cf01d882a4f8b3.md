Read the repository plan and existing C boundary before editing.
Complete the authorized summary, sampling and Monte Carlo C APIs and tests in capi/src/lib.rs.
Preserve caller-owned error details, stack-only adapters, and the existing core API.
Run focused C crate tests and tools/gate.sh; record findings and final validation here.
The current C layer has the part 7 Fault/finish boundary but no summary or Monte Carlo exports; tests will compare directly with core results and check error details.

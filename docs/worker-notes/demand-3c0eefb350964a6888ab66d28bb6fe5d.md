I will inspect the existing fixture generator and the retained gate finding.
I will correct only the nu=infinity coverage tolerance and m10 Monte Carlo probability.
I will regenerate fixtures and MANIFEST using the generator's documented command.
I will run the relevant fixture check and project gate, then record the outcome.
The generator dependencies are unavailable (`mpmath` import fails), and the gate stops on the stale generator hash.
I found the remaining unguarded infinite-nu derivative in the student-t CDF tolerance and guarded its zero limit.
Next I will retry generation, inspect available Python environments, and report whether fixture regeneration can run.
Generation still fails because mpmath is not installed; MANIFEST cannot be refreshed without running the oracle.
I will preserve fixtures as required, record that gate is blocked, and summarize changed fixture rows as unavailable.

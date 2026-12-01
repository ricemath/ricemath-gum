I will inspect the fixture generator and its existing focused failure.
I will correct only the authorized oracle logic and regenerate fixtures through its command.
I will check the manifest, focused behavior, and project gate, including the reported post-check.
The limit and p=0.99 behavior are present; local system Python lacks all oracle packages.
I found pyright installed but cannot validate its imports in this interpreter; next I will locate the authorized oracle runtime and run the generator there.
`tools/check_fixtures.py` passes and both fixture files contain finite infinite-nu coverage tolerances and p=0.99 m10 errors.
`nice -n 10 tools/gate.sh` completed with GATE GREEN. Pyright still reports five unavailable oracle imports; fixture regeneration cannot run because mpmath, numpy, scipy and sympy are absent.
Final: no code or fixture change was needed; report the environment-only pyright/generator limitation and preserve the green gate result.

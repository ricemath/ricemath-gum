I will inspect the fixture generator and gate setup, then correct the infinity tolerance and Monte Carlo count cases.
I will regenerate the two fixture files and their manifest from the generator's documented command.
I will address the reported Pyright import findings only if the repository configuration permits doing so within scope.
I will run the focused fixture checks and project gate, recording results and changed row counts here.
The generator was already using p=0.99 for the m10 row and had one explicit infinite-nu guard; I clarified the limit handling in both coverage scale paths. Fixture regeneration is blocked by missing SymPy in the available oracle environment; next I am running static checks and the project gate.
The runner blocks writing uv cache under the home directory, but a temporary cache works; SymPy is installed in the available oracle venv. I will run the documented generator and fixture checker, then re-run Pyright and the gate.
The fixture generator completed: 1795 f64 rows and 1778 f32 rows; all were rewritten from the generator. Next I am validating the manifest, changed-row totals, static diagnostics, and full gate.

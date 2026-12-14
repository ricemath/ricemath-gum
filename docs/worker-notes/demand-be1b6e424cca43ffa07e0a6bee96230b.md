I will inspect the gate and its setup to identify missing or mismatched prerequisites.
I will pin the formatter version and strengthen the prerequisite test within workflow files.
I will run focused checks and the project gate, then record the result.
The gate uses perltidy 20260826 locally; setup does not pin it. Setup also misses maturin, Python packaging modules and the PyO3 lockfile fetch. I will add regression checks first.

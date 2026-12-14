I will inspect the gate and its setup to identify missing or mismatched prerequisites.
I will pin the formatter version and strengthen the prerequisite test within workflow files.
I will run focused checks and the project gate, then record the result.
The gate uses perltidy 20260826 locally; setup does not pin it. Setup also misses maturin, Python packaging modules and the PyO3 lockfile fetch. I will add regression checks first.
The new test first failed on the missing perltidy pin. Setup now pins Perl tools and missing Python tools, fetches the PyO3 lockfile, and pins Node. All 78 focused tests pass. The full gate is running.
The expanded prerequisite test derives tool and target requirements from the gate and checks both gate workflows. Mutation checks found shared-provider diagnostic assertions that need adjustment. Ubuntu 24.04 package pins still need verified offline input.

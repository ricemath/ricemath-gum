# Worker notes: GUM-PYPI-PUBLISH-JOB
- Plan: rewrite .github/workflows/wheels.yml (py-v* trigger, pinned uses, publish job), add docs/python-release.md, add a workflow check to tools/gate.sh.
- Read AGENTS.md, workflow, gate.sh first; then edit.
- Done: wheels.yml rewritten (py-v trigger, publish job, pins), gate.sh check added and passes on head, docs/python-release.md written. Full gate not run (needs many tools).

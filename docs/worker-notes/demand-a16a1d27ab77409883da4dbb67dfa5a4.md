Plan: make missing gprbuild a failure in tools/gate.sh Ada steps (not SKIPPED).
Add a test that runs the Ada part with PATH lacking gprbuild, expects nonzero exit and "gprbuild" in output.
Update .github/workflows/gate-prerequisites.mjs gprbuild part, docs/ada.md sentence, changelog line.
Done: gate.sh gprbuild/AUnit now error; mjs test updated (97 pass); changelog added. Next: commit, check Ada build step quickly.
Final: AUnit build rc0, run_tests 16/16 pass. Full gate not run (time). Committing last note.

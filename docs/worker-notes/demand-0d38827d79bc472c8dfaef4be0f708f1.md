# demand-0d38827d79bc472c8dfaef4be0f708f1
Plan: bump every current-version place from 0.1.0 to 0.1.1 (not history, fixtures, dependencies), so the Python package matches the crate.
Add a gate check (python/pyproject.toml version equals root Cargo.toml) and run tools/gate.sh.
- surveyed git grep for 0.1.0 and the gate; next: inspect other spellings, then edit.
- bumped version places and lock lines (a nested/glob command was refused; used explicit paths), added gate check + 4 node tests, updated python-release.md; next: verify locks, run gate.
- 2026-12-09T03:13:14Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/demand-0d38827d79bc472c8dfaef4be0f708f1.md, excel/manifest.xml, excel/package.json.
- 2026-12-09T03:14:15Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/demand-0d38827d79bc472c8dfaef4be0f708f1.md, excel/manifest.xml, excel/package.json.

# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, decisions, design points G1 to G12, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, sympy, numpy and scipy as value sources for
   the oracle; no text source was read for the formulas). To add a source: check its licence, then add a
   row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code. The JCGM documents are free from the BIPM and may be read. Papers and books
   may be read only as the rule below permits.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures. Functions in docs/withdrawn.txt are closed: do not implement, repair, extend, test for values or port them, and do not add them to a language.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   Do not write code of another uncertainty or statistics library (for example the Python packages
   `uncertainties` and `scipy.stats`) from memory. scipy was called for route X values only; its code was
   not read.
4. Dependencies of the library: `libm` only (owner decision 2026-11-28), and the shared number crate (alias `num_core`), whose checked copy is in vendor/generated/num-core/. No other dependency, no
   dev-dependency and no other ricemath crate (also not `ricemath-uncertain`) without the owner's
   approval. Tests may call `libm`.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py`, `models.py`, `sampling.py` and `mirror.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (mpmath at 60 digits, sympy,
   exact fractions) and route X (numpy and scipy in float64) share no code with the crate. Route P is
   defined in the helpers of `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, sympy, numpy and scipy
   versions, the date and the precision. The tolerance of each row is in the row; the rules are in the
   header and in the helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, sympy, numpy and scipy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/scalar.rs`, `src/combine.rs`, `tests/common/`,
   `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal helpers of those files
   and the functions of the modules that its row depends on.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `forbid(unsafe_code)` without the cargo feature `simd`; the one exception is `mod simd;` in `src/lib.rs` (`src/simd/`, feature `simd`).
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std` (`powi`, `sqrt`, `abs` of a concrete float). Test files in `tests/` may use `std`.
9. A test file starts with `//!` lines, then `#![cfg(test)]`, then `mod common;` (and
   `#[path = "common/models.rs"] mod models;` or `#[path = "common/rng.rs"] mod rng;` when it needs
   them). `PLAN.md` design point G12 gives the reason.

## 4. Lint rule (lint standard v1)

1. This crate follows lint standard v1 (`tools/lint/`, the `[workspace.lints.*]` tables of `Cargo.toml`,
   `.cargo/config.toml`). New code passes it, and no row weakens `tools/lint/` or the lint tables.
2. An exception is `#[expect(<lint>, reason = "...")]` on the smallest item, never `#[allow]`; each one
   adds its count to `tools/lint/baseline.txt` in the same change. The baseline only shrinks.
   `tools/lint/check_lints.py` (in the gate) checks this. Today it holds one exception: the conversion
   from `f64` to `f32` in `src/float.rs`.
3. Tests compare floats by bits or with a bound (`common::replay`), not with `==` (the lint `float_cmp`).

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, clause, DOI or locator that you did not read. A
   missing locator is written `missing`. In the seed every citation is `read: none`: JCGM 100 and JCGM 101
   were not read (they were not on the machine of the seed session, and nothing was downloaded).

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with the lint tables of `Cargo.toml` as errors, standard names
   and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and checks all required programs, targets and modules before any gate step; a missing tool fails the gate.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Gum) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.gum`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `GUM`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`).
    The foundation row also edits this file, `tools/gate.sh`, and the Ada optional-tool
    checks in `.github/workflows/gate-prerequisites.mjs`. Keep each subprogram at most
    80 lines and each row at most 800 lines. The library has no Alire dependency;
    AUnit is for tests only. Use Ada 2022 and `-ffp-contract=off`. Build under
    `target/ada` with `ADA_BUILD_ROOT`. Use `SPARK_Mode => Off` for float units,
    with a one-line reason, and `On` for other library units. A lint exception uses
    `pragma Annotate (Gnatcheck, Exempt_On, "Rule", "reason");` and the matching
    `Exempt_Off` at the smallest scope. Do not weaken the rules. Use generic
    elementary functions for math. Replay the unchanged fixture tolerances.

13. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
    `docs/methods/<module>.md` (or a `same-as` entry). A function whose source or derivation is not complete goes
    into `docs/missing-citations.txt` with a reason, never into `docs/bibliography/first-gaps.txt`, which only gets
    shorter. A function whose only named source is a paid standard stays in the gap list with the reason "only a
    paid standard; closed by the owner's decision of 2026-12-25" and is not extended. `tools/bibliography.py --check`
    (in the gate) checks this; `--write` writes the generated files. See `docs/bibliography/README.md`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, decisions, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/scalar.rs` | The shared API: the float trait, the error type and input checks, the `Scalar` and `Model` traits (seed; rows do not edit) |
| `src/combine.rs` | The law of propagation of first order (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helper, test models, random source (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle (mpmath, sympy), the sampling methods, the float mirror (numpy) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration, `check_lints.py`, the baselines |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details

The last argument of each fallible C function is a caller-owned detail pointer; null is allowed.
`rm_gum_error_kind`, `rm_gum_error_kind_name` and `rm_gum_version` have no detail argument.
Use compact `Fault` errors and call `finish` last, after panic handling.
Check nulls, call the core, write outputs on success, write details, then return the code.
The code gives the C argument position; `field` gives the core input name.
Keep no stored error state; each call in progress uses its own detail struct.

## Language folders

- `kotlin/`, `php/`, `swift/` and `vb/` each hold a package, its tests, its page and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

A Rust test that reads a joined file gets its text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR), so `cargo test --offline` passes in a fresh clone where `tools/parts.py --write` never ran. Use no `include_str!` and no read_to_string of a joined file. A test that reads files outside the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

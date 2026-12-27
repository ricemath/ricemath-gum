# Bibliography register

Every public function of the crate shows where its method comes from and how it works inside. The
statement must be true, so a gap stays visible until it is closed. The website reads these files.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data
  were checked and the date, or "no". A check of the data does not prove that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. Keys: `kind`;
  `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula,
  algorithm, constants, range or see-also. `same-as` entries have `of` = the plain function and no refs.
  Optional `differs` records how the implementation differs from the cited formula or procedure,
  including equivalent numerical forms. Use `note` to explain a formula absent from a work; keep that
  ref's locator `missing` and read value `none` rather than claiming a nearby formula as its source.
  Page numbers are the printed page numbers unless explicitly labelled as PDF page numbers.
- `kind`: published (a correlation or standard), textbook, derived (this repository derives it), definition
  (a definition or simple helper), algorithm, constants, same-as (a bulk, `_u`, `_into` or typed form).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.
- `docs/withdrawn.txt` lists closed functions: kind `definition`, note `withdrawn`, no refs, no method,
  not in the gap list.

## When a function is complete

It is `definition` or `derived`, with the definition or a full derivation from stated starting equations
in its section; or another kind with one ref that has a locator and `read` direct or via; or `same-as` a
complete function. Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and
`locator = "missing"`.

## Rules

Write what the code does. Never invent a reference, page or equation. A free paper gives the formula,
not the right to copy its text, tables or figures. Use only sources that the owner decision of
2026-12-25 in `AGENTS.md` allows.

## Tool

`python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) fails, with the name and what to write, when a
public function has no entry and is not in the gap list; a complete function is in the gap list; a gap name
is not in `first-gaps.txt`; a name is not in `src/`; a ref names no work; `via` or a heading is missing; a
direct or via ref has no locator; a spec citation with `work:` says more than the register; or a written
file differs from what `--write` gives. `--write` writes `works.bib`, `docs/pages/bibliography.md`, the
`# References` part of each rustdoc, the Sources line of each function in `docs/pages/functions.md` and
one line of `README.md`. Tests: `tests/bibliography/main.rs`.

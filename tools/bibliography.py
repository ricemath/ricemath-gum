"""Register of the sources and methods of the public functions (standard library only).

Reads docs/bibliography/works.toml, functions.toml, first-gaps.txt, docs/missing-citations.txt,
docs/withdrawn.txt, docs/methods/*.md and the public functions of src/*.rs.

  --check  fail, with the name and what to write, when the register is wrong
           or a written file is old
  --write  write works.bib, docs/pages/bibliography.md, the `# References` part of the rustdoc,
           the Sources line of docs/pages/functions.md and the line of README.md
  --root D use the folder D, not the repository (the tests use this)

The form is explained in docs/bibliography/README.md.
"""

import pathlib
import re
import sys
import tomllib

KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct": 2, "via": 1, "none": 0}
NO_LOCATOR = {"", "missing"}
B0, B1 = "<!-- bib:start -->", "<!-- bib:end -->"


def public_functions(src: pathlib.Path) -> dict[str, str]:
    """Map each public function name (`f` or `Type::f`) to its module (file stem)."""
    found: dict[str, str] = {}
    for path in sorted(src.glob("*.rs")):
        cur = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                m = re.match(r"impl(?:<.*?>)?\s+([A-Z]\w*)", line)
                cur = m.group(1) if m and " for " not in line else None
            elif line.startswith("}"):
                cur = None
            m = re.match(r"^(\s*)pub (?:const )?(?:unsafe )?fn (\w+)", line)
            if m:
                if not m.group(1):
                    found[m.group(2)] = path.stem
                elif cur:
                    found[f"{cur}::{m.group(2)}"] = path.stem
    return found


def slug(heading: str) -> str:
    """Return the anchor of a heading text."""
    return (
        re.sub(r"[^a-z0-9 _-]", "", heading.lower().replace("`", ""))
        .strip()
        .replace(" ", "-")
    )


def anchors(path: pathlib.Path) -> set[str]:
    """Return the anchors of the headings of a markdown file."""
    if not path.exists():
        return set()
    return {
        slug(m.group(1))
        for m in re.finditer(
            r"^#+\s+(.*)$", path.read_text(encoding="utf-8"), re.MULTILINE
        )
    }


class Register:
    """The data of one repository folder."""

    def __init__(self, root: pathlib.Path) -> None:
        """Load the register under `root`."""
        self.root = root
        self.bib = root / "docs" / "bibliography"

        def load(p: pathlib.Path) -> dict:
            return tomllib.loads(p.read_text(encoding="utf-8")) if p.exists() else {}

        self.works = load(self.bib / "works.toml")
        self.funcs = load(self.bib / "functions.toml")
        self.public = public_functions(root / "src")
        self.first = self.names(self.bib / "first-gaps.txt")
        self.gaps = self.names(root / "docs" / "missing-citations.txt")
        self.withdrawn = self.names(root / "docs" / "withdrawn.txt")

    @staticmethod
    def names(path: pathlib.Path) -> dict[str, str]:
        """Map the first column of a text file to the rest of its line."""
        out: dict[str, str] = {}
        if path.exists():
            for ln in path.read_text(encoding="utf-8").splitlines():
                if ln.strip():
                    k, _, v = ln.partition("\t")
                    out[k.strip()] = v.strip()
        return out

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Return True when the function is complete by the rule of the README."""
        e = self.funcs.get(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            return True
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator", "") not in NO_LOCATOR
            and r.get("role") != "see-also"
            for r in e.get("refs", [])
        )

    def check(self) -> list[str]:
        """Return the faults of the register."""
        return (
            self.check_works()
            + self.check_funcs()
            + self.check_withdrawn()
            + self.check_coverage()
            + self.check_lists()
            + self.check_specs()
        )

    def check_works(self) -> list[str]:
        """Return the faults of works.toml."""
        bad: list[str] = []
        for key, w in self.works.items():
            if w.get("kind") not in WORK_KINDS:
                bad.append(
                    f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}"
                )
            bad += [
                f"works.toml [{key}]: write `{f}`"
                for f in ("authors", "title", "year", "checked")
                if f not in w
            ]
        return bad

    def check_method(self, name: str, e: dict) -> list[str]:
        """Return the faults of the method link of one entry."""
        m = re.fullmatch(r"(docs/methods/[\w.-]+\.md)#(.+)", e.get("method", ""))
        if not m:
            return [
                f'functions.toml [{name}]: write method = "docs/methods/<module>.md#<heading>"'
            ]
        if slug(m.group(2)) not in anchors(self.root / m.group(1)):
            return [
                f"functions.toml [{name}]: heading #{m.group(2)} is missing in {m.group(1)}"
            ]
        return []

    def check_funcs(self) -> list[str]:
        """Return the faults of each entry of functions.toml."""
        bad: list[str] = []
        for name, e in self.funcs.items():
            if name not in self.public:
                bad.append(f"functions.toml [{name}]: no such public function in src/")
                continue
            kind = e.get("kind")
            if kind not in KINDS:
                bad.append(
                    f"functions.toml [{name}]: kind must be one of {sorted(KINDS)}"
                )
            if kind == "same-as":
                if e.get("of") not in self.public:
                    bad.append(
                        f"functions.toml [{name}]: `of` must name a public function"
                    )
                continue
            if name in self.withdrawn:
                continue
            bad += self.check_method(name, e)
            for r in e.get("refs", []):
                bad += self.check_ref(name, r)
        return bad

    def check_withdrawn(self) -> list[str]:
        """Return the faults of the withdrawn names."""
        bad: list[str] = []
        for name in self.withdrawn:
            e = self.funcs.get(name)
            if name not in self.public:
                bad.append(f"withdrawn.txt: {name} is not a public function of src/")
            if (
                e is None
                or e.get("kind") != "definition"
                or e.get("note") != "withdrawn"
                or e.get("refs")
            ):
                bad.append(
                    f"functions.toml [{name}]: write kind = "
                    '"definition", note = "withdrawn", no refs'
                )
            if name in self.gaps:
                bad.append(
                    f"missing-citations.txt: {name} is withdrawn: remove it from the gap list"
                )
        return bad

    def check_coverage(self) -> list[str]:
        """Return the faults of entries against the gap list."""
        bad: list[str] = []
        for name in sorted(set(self.public) - set(self.withdrawn)):
            if name not in self.funcs and name not in self.gaps:
                bad.append(
                    f"{name}: no entry in functions.toml and not in "
                    "docs/missing-citations.txt; write an entry"
                )
            elif (
                name in self.funcs and not self.complete(name) and name not in self.gaps
            ):
                bad.append(
                    f"{name}: incomplete; add `{name}<TAB>reason` to docs/missing-citations.txt"
                )
            elif name in self.gaps and self.complete(name):
                bad.append(
                    f"{name}: complete; remove it from docs/missing-citations.txt"
                )
        return bad

    def check_lists(self) -> list[str]:
        """Return the faults of the gap list and first-gaps.txt."""
        bad: list[str] = []
        for name in self.gaps:
            if name not in self.public:
                bad.append(
                    f"missing-citations.txt: {name} is not a public function of src/"
                )
            if name not in self.first:
                bad.append(
                    f"missing-citations.txt: {name} is not in first-gaps.txt; "
                    "the gap list only gets shorter"
                )
        bad += [
            f"first-gaps.txt: {name} is not a public function of src/"
            for name in self.first
            if name not in self.public
        ]
        return bad

    def check_ref(self, name: str, r: dict) -> list[str]:
        """Return the faults of one ref."""
        bad = []
        where = f"functions.toml [{name}]"
        if r.get("work") not in self.works:
            bad.append(f"{where}: ref names no work in works.toml: {r.get('work')}")
        if r.get("role") not in ROLES:
            bad.append(f"{where}: role must be one of {sorted(ROLES)}")
        read = r.get("read")
        if read not in READS:
            bad.append(f"{where}: read must be direct, via or none")
        if read == "via" and r.get("via") not in self.works:
            bad.append(
                f"{where}: read = via needs `via` = the key of the work that was read"
            )
        if read in ("direct", "via") and r.get("locator", "") in NO_LOCATOR:
            bad.append(
                f"{where}: a {read} ref to {r.get('work')} needs a locator that was read"
            )
        return bad

    def best_read(self, work: str) -> int:
        """Return the strongest read state of a work in the register."""
        return max(
            (
                READS.get(r.get("read"), 0)
                for e in self.funcs.values()
                for r in e.get("refs", [])
                if r.get("work") == work
            ),
            default=0,
        )

    def check_specs(self) -> list[str]:
        """Check that a spec citation with `work:` says no more than the register."""
        bad = []
        for p in sorted((self.root / "spec").glob("*.yaml")):
            text = p.read_text(encoding="utf-8")
            for raw in re.split(r"\n  - source:", text)[1:]:
                block = raw.split("\nvalidation:")[0]
                w = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
                if not w:
                    continue
                key = w.group(1).strip("\"'")
                rd = re.search(r"^\s+read:\s*(\w+)", block, re.MULTILINE)
                if key not in self.works:
                    bad.append(f"{p.name}: citation names no work: {key}")
                elif rd and READS.get(rd.group(1), 0) > self.best_read(key):
                    bad.append(
                        f"{p.name}: citation of {key} says read {rd.group(1)}; "
                        "the register says less"
                    )
        return bad

    # ----- written files -----

    def cite(self, key: str) -> str:
        """Return the plain citation of a work."""
        w = self.works[key]
        s = "; ".join(w.get("authors", [])) + f" ({w.get('year')}). {w.get('title')}."
        cont = w.get("container")
        if cont:
            s += f" {cont}"
            if w.get("volume"):
                s += f" {w['volume']}"
                if w.get("issue"):
                    s += f"({w['issue']})"
            if w.get("pages"):
                s += f", {w['pages']}"
            s += "."
        if w.get("edition"):
            s += f" {w['edition']} edition."
        if w.get("publisher"):
            s += f" {w['publisher']}."
        if w.get("doi"):
            s += f" doi:{w['doi']}"
        elif w.get("url"):
            s += f" {w['url']}"
        return s.strip()

    def words(self, r: dict) -> str:
        """Return the read state of a ref in plain words."""
        if r["read"] == "direct":
            return "read directly"
        if r["read"] == "via":
            return f"taken from {self.works[r['via']]['title']}, which was read"
        return "not read"

    def users(self) -> dict[str, list[tuple[str, dict]]]:
        """Map each work to the (function, ref) pairs that use it."""
        out: dict[str, list[tuple[str, dict]]] = {k: [] for k in self.works}
        for name, e in sorted(self.funcs.items()):
            for r in e.get("refs", []):
                if r.get("work") in out:
                    out[r["work"]].append((name, r))
        return out

    def bib_text(self) -> str:
        """Return works.bib."""
        out = []
        for key, w in self.works.items():
            typ = {"paper": "article", "book": "book", "report": "techreport"}.get(
                w["kind"], "misc"
            )
            fields = {
                "author": " and ".join(w["authors"]),
                "title": w["title"],
                "year": w["year"],
            }
            for k, b in (
                ("container", "journal" if typ == "article" else "howpublished"),
                ("volume", "volume"),
                ("issue", "number"),
                ("pages", "pages"),
                ("publisher", "publisher"),
                ("edition", "edition"),
                ("doi", "doi"),
                ("url", "url"),
            ):
                if w.get(k):
                    fields[b] = w[k]
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields.items())
            out.append(f"@{typ}{{{key},\n{body}\n}}\n")
        return "\n".join(out)

    def page_text(self) -> str:
        """Return docs/pages/bibliography.md."""
        out = [
            "# Bibliography",
            "",
            (
                "Each work, the functions that use it and what was read. "
                "Written by `tools/bibliography.py --write`."
            ),
            "",
        ]
        for key, uses in self.users().items():
            w = self.works[key]
            out += [
                f"## {key}",
                "",
                self.cite(key),
                "",
                f"Publication data checked: {w['checked']}.",
                "",
            ]
            if not uses:
                out += ["No function uses this work yet.", ""]
            for name, r in uses:
                out.append(
                    f"- `{name}`: {r.get('role')}, {r.get('locator')}; {self.words(r)}."
                )
            out.append("")
        return "\n".join(out).rstrip("\n") + "\n"

    @staticmethod
    def span(text: str) -> str:
        """Return a markdown code span; double fence when the text has a backtick."""
        return f"`` {text} ``" if "`" in text else f"`{text}`"

    def rustdoc_block(self, name: str, indent: str) -> list[str]:
        """Return the `# References` lines of one function."""
        e = self.funcs[name]
        lines = ["", "# References", "", B0, f"Method: `{e['method']}`", ""]
        lines.extend(
            f"- {self.span(self.cite(r['work']))} `{r.get('locator')}`: "
            f"{r.get('role')}; {self.words(r)}."
            for r in e.get("refs", [])
        )
        if name in self.gaps:
            lines += ["", f"Source gap: `{self.gaps[name]}`."]
        lines.append(B1)
        return [(indent + "///" + (" " + ln if ln else "")) for ln in lines]

    def src_text(self, path: pathlib.Path) -> str:
        """Return a source file with the generated References parts."""
        lines = path.read_text(encoding="utf-8").split("\n")
        out: list[str] = []
        i, cur = 0, None
        while i < len(lines):
            ln = lines[i]
            if ln.startswith("#[cfg(test)]"):
                out += lines[i:]
                break
            # drop an old block: blank doc line, heading, blank doc line, start .. end
            if ln.strip() == "/// # References" and out and out[-1].strip() == "///":
                j = i
                while j < len(lines) and B1 not in lines[j]:
                    j += 1
                out.pop()
                i = j + 1
                continue
            if ln.startswith("impl"):
                m = re.match(r"impl(?:<.*?>)?\s+([A-Z]\w*)", ln)
                cur = m.group(1) if m and " for " not in ln else None
            elif ln.startswith("}"):
                cur = None
            m = re.match(r"^(\s*)pub (?:const )?(?:unsafe )?fn (\w+)", ln)
            if m:
                name = (
                    m.group(2)
                    if not m.group(1)
                    else (f"{cur}::{m.group(2)}" if cur else "")
                )
                e = self.funcs.get(name)
                if e and e.get("kind") != "same-as" and name not in self.withdrawn:
                    k = len(out)
                    while k > 0 and out[k - 1].lstrip().startswith("#["):
                        k -= 1
                    out[k:k] = self.rustdoc_block(name, m.group(1))
            out.append(ln)
            i += 1
        return "\n".join(out)

    def sources_line(self, name: str) -> str:
        """Return the Sources line of a function page."""
        e = self.funcs[name]
        if e.get("kind") == "same-as":
            return f"**Sources:** {B0} same as `{e.get('of')}`. {B1}"
        refs = (
            "; ".join(
                f"{self.works[r['work']]['title']}, {r.get('locator')} ({self.words(r)})"
                for r in e.get("refs", [])
            )
            or "no source"
        )
        return f"**Sources:** {B0} {refs}. Method: {e['method']}. {B1}"

    def page_functions(self, text: str) -> str:
        """Return docs/pages/functions.md with the Sources lines."""
        text = re.sub(
            r"\n\n\*\*Sources:\*\* " + re.escape(B0) + r".*?" + re.escape(B1), "", text
        )
        out: list[str] = []
        sec = None

        def flush() -> None:
            if sec and sec in self.funcs and sec not in self.withdrawn:
                while out and out[-1] == "":
                    out.pop()
                out.extend(["", self.sources_line(sec), ""])

        for ln in text.split("\n"):
            if ln.startswith("#"):
                flush()
                sec = ln[4:].strip() if ln.startswith("### ") else None
            out.append(ln)
        flush()
        return "\n".join(out)

    def readme_line(self) -> str:
        """Return the README line with the true counts."""
        total = len(self.public)
        done = sum(1 for n in self.public if self.complete(n))
        return (
            f"{B0}\nSources: {done} of {total} public functions show a complete source and method; "
            "the others are in the gap list. "
            f"See [docs/pages/bibliography.md](docs/pages/bibliography.md).\n{B1}"
        )

    def readme_text(self, text: str) -> str:
        """Return README.md with the line."""
        block = self.readme_line()
        if B0 in text:
            return re.sub(
                re.escape(B0) + r".*?" + re.escape(B1),
                lambda _: block,
                text,
                flags=re.DOTALL,
            )
        head, sep, rest = text.partition("\n\n")
        return head + sep + block + "\n\n" + rest

    def outputs(self) -> dict[pathlib.Path, str]:
        """Map each written file to its text."""
        r = self.root
        out: dict[pathlib.Path, str] = {
            self.bib / "works.bib": self.bib_text(),
            r / "docs" / "pages" / "bibliography.md": self.page_text(),
        }
        for p in sorted((r / "src").glob("*.rs")):
            out[p] = self.src_text(p)
        fp = r / "docs" / "pages" / "functions.md"
        if fp.exists():
            out[fp] = self.page_functions(fp.read_text(encoding="utf-8"))
        rp = r / "README.md"
        if rp.exists():
            out[rp] = self.readme_text(rp.read_text(encoding="utf-8"))
        return out


def main(argv: list[str]) -> int:
    """Run --check or --write; return the exit code."""
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1])
    reg = Register(root)
    if "--write" in argv:
        for p, t in reg.outputs().items():
            old = p.read_text(encoding="utf-8") if p.exists() else None
            if old != t:
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(t, encoding="utf-8")
        return 0
    if "--check" in argv:
        bad = reg.check()
        # the written files are compared only when the register itself is right
        for p, t in reg.outputs().items() if not bad else []:
            old = p.read_text(encoding="utf-8") if p.exists() else None
            if old != t:
                bad.append(
                    f"{p.relative_to(root)}: differs from what --write gives; "
                    "run tools/bibliography.py --write"
                )
        for b in bad:
            print(f"bibliography: {b}")
        if not bad:
            print("bibliography check: ok")
        return 1 if bad else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

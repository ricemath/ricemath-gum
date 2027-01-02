#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.local/opt/gnatcheck/gate-bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
gate_dir=${BASH_SOURCE[0]}
case "$gate_dir" in */*) gate_dir=${gate_dir%/*} ;; *) gate_dir=. ;; esac
cd "$gate_dir/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; return 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || missing_tool "$1"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || { printf 'gate: ERROR: cannot list installed Rust targets\n' >&2; return 1; }
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) missing_tool "Rust target $1" ;;
  esac
}

# Check all prerequisites before any build or scoped gate step. Report every absence together.
require_tools() {
  local missing=0 tool module package component target
  for tool in "$@"; do
    require_tool "$tool" || missing=1
  done
  if command -v rustup >/dev/null 2>&1; then
    for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
      require_target "$target" || missing=1
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in Test2::V0 Perl::Tidy; do
      perl -M"$module" -e1 2>/dev/null || { missing_tool "Perl module $module" || missing=1; }
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel pip venv; do
      python3 -c 'import importlib, sys; importlib.import_module(sys.argv[1])' "$module" 2>/dev/null || {
        missing_tool "Python module $module" || missing=1
      }
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for package in testthat codetools; do
      Rscript -e "library($package)" >/dev/null 2>&1 || { missing_tool "R package $package" || missing=1; }
    done
  fi
  for package in @types/node typescript-eslint; do
    [ -d "$JS_TOOLS/node_modules/$package" ] || { missing_tool "JavaScript package $package" || missing=1; }
  done
  if command -v cargo >/dev/null 2>&1; then
    for component in rustfmt clippy; do
      tool=$component
      [ "$component" != rustfmt ] || tool=fmt
      cargo "$tool" --version >/dev/null 2>&1 || { missing_tool "Rust component $component" || missing=1; }
    done
  fi
  if command -v gprls >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then
    gprls -aP "$(dirname "$(command -v gprbuild)")/../share/gpr" -P aunit >/dev/null 2>&1 || {
      missing_tool "AUnit (aunit.gpr)" || missing=1
    }
  fi
  return "$missing"
}

# Gate prerequisite list. Only programs started by gate steps or their scripts belong here.
require_tools c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports \
  golangci-lint gfortran fpm mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic \
  perltidy podchecker prove python3 ruff rustup staticcheck tsc wine \
  x86_64-w64-mingw32-gcc eslint prettier qemu-aarch64 aarch64-linux-gnu-gcc \
  gprbuild gprls gnatcheck gnatformat gnatprove java javac jar dotnet R Rscript \
  maturin gofmt kotlinc php swift unshare pkg-config nm make rustc \
  bash sh git find sort awk grep sed diff cmp tar gzip stat readlink timeout nice \
  mkdir mktemp cp mv rm cat ls head tail tee touch cut basename dirname env date chmod xz ar as ld

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow files name no retired macOS runner (macos-13, macos-14)"
node --input-type=module <<'JS'
import { readdirSync, readFileSync, existsSync } from 'node:fs';
const directory = '.github/workflows';
const retired = /\bmacos-1[34]\b/;
for (const file of existsSync(directory) ? readdirSync(directory).filter((f) => f.endsWith('.yml')) : []) {
  const lines = readFileSync(`${directory}/${file}`, 'utf8').split(/\r?\n/);
  for (const [index, line] of lines.entries()) {
    if (retired.test(line)) {
      console.error(`gate: ERROR: ${directory}/${file}:${index + 1}: retired runner macos-13 or macos-14; use macos-15-intel or macos-15`);
      process.exitCode = 1;
    }
  }
}
JS

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { readdirSync, readFileSync, existsSync } from 'node:fs';
const directory = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
for (const file of existsSync(directory) ? readdirSync(directory).filter((f) => f.endsWith('.yml')) : []) {
  const lines = readFileSync(`${directory}/${file}`, 'utf8').split(/\r?\n/);
  for (const [index, line] of lines.entries()) {
    if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
      console.error(`gate: ERROR: ${directory}/${file}:${index + 1}: workflow action must use a full commit hash and # TAG`);
      process.exitCode = 1;
    }
  }
}
JS

step "workflow action pins: no known-bad commit, full 40-hex commit hashes (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm.yml: publish only on tag npm-v*, from environment npm; manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflows: before-script-linux changes the directory only in a subshell (standard-library check)"
python3 -I tools/check_wheels_before_script.py --self-test
python3 -I tools/check_wheels_before_script.py .github/workflows

step "third-party notices: NOTICE holds the licence text of each compiled crate (tools/third_party_notices.py)"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'PYTHON'
import pathlib
import sys

checks = [
    ("wasm/build-npm.sh", "cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/", "npm package"),
    (".github/workflows/c-release.yml", 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"', "C archive"),
    (".github/workflows/wheels.yml", "cp -f LICENSE-MIT LICENSE-APACHE NOTICE python/", "wheel"),
]
for path, text, what in checks:
    if text not in pathlib.Path(path).read_text(encoding="utf-8"):
        sys.exit(f"gate: ERROR: {path} must copy NOTICE into the {what}")
PYTHON

step "wheels.yml: py-v* tag trigger, publish job to PyPI pyrmathgum, id-token only in publish"
python3 -I - <<'PYTHON'
import pathlib
import re
import sys

text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
problems = []


def block(name):
    # The text of a top-level job, from its name line to the next job name line.
    match = re.search(r"^  " + re.escape(name) + r":\n(.*?)(?=^  \w[\w-]*:\n|\Z)", text, re.M | re.S)
    return match[1] if match else ""


tags = re.findall(r'^\s*tags:\s*\[(.*?)\]', text, re.M)
if tags != ['"py-v*"']:
    problems.append("the push trigger must be tags [\"py-v*\"] only")
if not re.search(r"^  workflow_dispatch:", text, re.M):
    problems.append("workflow_dispatch trigger is missing")
publish = block("publish")
if not publish:
    problems.append("job publish is missing")
else:
    if not re.search(r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", publish, re.M):
        problems.append("job publish must need the build job wheels")
    if not re.search(r"startsWith\(github\.ref, 'refs/tags/py-v'\)", publish):
        problems.append("job publish must run only on refs/tags/py-v")
    if not re.search(r"^      name: pypi$", publish, re.M):
        problems.append("job publish must use environment pypi")
    if not re.search(r"^      url: https://pypi\.org/p/pyrmathgum$", publish, re.M):
        problems.append("job publish environment url must be https://pypi.org/p/pyrmathgum")
    if not re.search(r"^      id-token: write$", publish, re.M):
        problems.append("job publish needs id-token: write")
    if "pyproject.toml" not in publish or "GITHUB_REF" not in publish:
        problems.append("job publish must check the version against the tag")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        problems.append("job publish must publish with pypa/gh-action-pypi-publish")
    if "pyrmathgum-" not in publish:
        problems.append("job publish must check the file names of dist")
for name in re.findall(r"^  (\w[\w-]*):\n", text, re.M):
    if name != "publish" and "id-token" in block(name):
        problems.append(f"job {name} must not set id-token")
if "id-token" in text.split("\njobs:", 1)[0]:
    problems.append("id-token must not be set at the top level")
if problems:
    sys.exit("gate: ERROR: wheels.yml: " + "; ".join(problems))
PYTHON

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYTHON'
import json
import pathlib
import re
import sys


def check():
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))

    def field(name):
        values = re.findall(r"^" + re.escape(name) + r":\s*([^\n]*)$", citation, re.M)
        if len(values) != 1:
            raise ValueError(f"CITATION.cff needs exactly one {name}")
        value = values[0].strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        return value

    if field("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff cff-version must be 1.2.0")
    title = field("title")
    if not title or zenodo["title"] != title:
        raise ValueError("release titles must match and be nonempty")
    if field("license") != "MIT OR Apache-2.0" or zenodo["license"] != "MIT OR Apache-2.0":
        raise ValueError("release license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        if zenodo[key] != "":
            raise ValueError(f".zenodo.json {key} must be empty")
    creators = zenodo["creators"]
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json needs creators")
    for creator in creators:
        if creator["orcid"] != "":
            raise ValueError(".zenodo.json creator orcid must be empty")
    for match in re.finditer(r"^\s*(?:-\s*)?(orcid|doi|date-released):([^\n]*)$", citation, re.M):
        if match[2].strip() != '""':
            raise ValueError(f"CITATION.cff {match[1]} must be absent or an empty string")


try:
    check()
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
PYTHON

step "Python version: python/pyproject.toml equals the root Cargo.toml"
python3 -I - <<'PYTHON'
import pathlib
import sys
import tomllib

try:
    crate = tomllib.loads(pathlib.Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    python = tomllib.loads(pathlib.Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"gate: ERROR: Python version: {error!r}")
if python != crate:
    sys.exit(f"gate: ERROR: Python version: python/pyproject.toml has {python}, Cargo.toml has {crate}")
PYTHON

step "crates.io package: file list and size"
python3 -I - <<'PYTHON'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

# Files and folders (ending in /) outside src/ and tests/ that a test reads: the extra
# paths of the include list of Cargo.toml.
EXTRA = (
    "capi/include/ricemath_gum.h",
    "docs/guide/",
    "docs/metadata.toml",
    "docs/sverif/report.md",
    "docs/validation-report.json",
    "tools/lint/check_fn_docs.py",
    "wasm/js/gum.d.ts",
)
ALLOWED = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
    *EXTRA,
}
PREFIXES = ("src/", "tests/", "examples/", *(e for e in EXTRA if e.endswith("/")))
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if path not in ALLOWED and not path.startswith(PREFIXES):
        fail(f"path {path} is not allowed in the package (Cargo.toml include)")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file {path} is not in the package")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYTHON

step "crates.io package: tests run in the unpacked package (no python3, node or git)"
python3 -I - <<'PYTHON'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
# The offline index does not list ricemath-core 0.1.3: the checked copy of the shared number crate
# gives the patch (the [patch.crates-io] table of the repository is not in the package).
patch_config = f"patch.crates-io.ricemath-core.path='{root}/vendor/generated/num-core'"
for old in glob.glob("target/package/ricemath-gum-*.crate"):
    os.unlink(old)
result = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", patch_config],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    sys.exit(f"gate: ERROR: package test: cargo package failed: {result.stderr.strip()}")
crates = glob.glob("target/package/ricemath-gum-*.crate")
if len(crates) != 1:
    sys.exit(f"gate: ERROR: package test: expected exactly one .crate file, found {len(crates)}")
# A test binary keeps the folder of its package in it: a fresh target folder avoids a binary of an older unpack.
shutil.rmtree(os.path.join(root, "target", "package-test"), ignore_errors=True)
work = tempfile.mkdtemp(prefix="gum-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(os.path.join(work, "unpacked"))
    (package_dir,) = glob.glob(os.path.join(work, "unpacked", "ricemath-gum-*"))
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if not found:
            sys.exit(f"MISSING TOOL: {tool}")
        os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bin_dir, tool)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ, PATH=bin_dir, CARGO_TARGET_DIR=os.path.join(root, "target", "package-test"))
    env.pop("RICEMATH_REPO_TESTS", None)
    env.setdefault("HOME", os.path.expanduser("~"))
    run = subprocess.run(
        ["cargo", "test", "--offline", "--config", patch_config], cwd=package_dir, env=env,
        capture_output=True, text=True, check=False,
    )
    if run.returncode != 0:
        print(run.stdout)
        print(run.stderr, file=sys.stderr)
        sys.exit(f"gate: ERROR: package test: cargo test failed (exit {run.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("gate: ERROR: package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYTHON

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "bibliography register: sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check

step "withdrawn functions: rustdoc, link and error (standard-library check)"
python3 -I tools/check_withdrawn.py --self-test
python3 -I tools/check_withdrawn.py


# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done

step "user pages: plain words, Languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user text: no plan rows and no task names in user pages, spec citations or src doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "ARM64 SIMD prerequisites"
for tool in qemu-aarch64 aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings
cargo clippy --offline --locked $J -p ricemath-gum --all-targets --features simd -- -D warnings

step "ARM64 SIMD clippy"
cargo clippy --offline --locked $J -p ricemath-gum --all-targets --target aarch64-unknown-linux-gnu --features simd -- -D warnings
cargo clippy --offline --locked $J -p ricemath-gum --lib --target aarch64-unknown-linux-gnu --no-default-features --features simd -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No step: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "repository basics: self-test, then the check (tools/check_basics.py)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "parts list and pkg-config file of the C library (tools/make_sbom.py, tools/c_pkg_config.py)"
if [ -f capi/tests/smoke.c ] && ls target/release/libricemath_gum_capi.so > /dev/null 2>&1; then
  PKG_DIR=$(mktemp -d)
  ROOT_DIR=$PWD
  (cd "$PKG_DIR" && python3 -I "$ROOT_DIR/tools/make_sbom.py" ricemath-gum-capi sbom.cdx.json && test -s sbom.cdx.json)
  mkdir -p "$PKG_DIR/pkg/include" "$PKG_DIR/pkg/lib"
  cp capi/include/*.h "$PKG_DIR/pkg/include/"
  cp target/release/libricemath_gum_capi.so "$PKG_DIR/pkg/lib/"
  python3 -I tools/c_pkg_config.py "$PKG_DIR/pkg" ricemath_gum_capi
  PKG_CONFIG_PATH="$PKG_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_gum_capi
  # shellcheck disable=SC2046
  gcc -std=c99 $(PKG_CONFIG_PATH="$PKG_DIR/pkg/lib/pkgconfig" pkg-config --cflags ricemath_gum_capi) capi/tests/smoke.c \
    $(PKG_CONFIG_PATH="$PKG_DIR/pkg/lib/pkgconfig" pkg-config --libs ricemath_gum_capi) -Wl,-rpath,"$PKG_DIR/pkg/lib" -o "$PKG_DIR/smoke"
  "$PKG_DIR/smoke" > /dev/null
else
  echo "No step: no C smoke test or no C shared library"
fi
step "COBOL tests: build and run all tests of cobol/ against the C library"
sh cobol/tools/run_tests.sh

step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No step: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace
cargo test --offline --locked $J -p ricemath-gum --features simd

step "batch benchmark document tests"
cargo test --offline --locked $J -p ricemath-gum --features simd --bench batch

step "ARM64 batch tests under QEMU"
cargo test --offline --locked $J -p ricemath-gum --target aarch64-unknown-linux-gnu --features simd --test batch --test batch_simd
cargo test --offline --locked $J -p ricemath-gum --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch --test batch_simd
node --test tests/gate-arm64.mjs

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-gum-capi
mkdir -p target/capi

step "C library: the exported names are the names of the header"
python3 -I tools/check_language_functions.py --exports target/release/libricemath_gum_capi.so

step "Java gate rejects compile errors and warnings; pages link to Java"
node --test tests/gate-java.mjs

step "Java binding: javac with warnings as errors, then the Java tests"
bash tools/java_check.sh

step "C# binding: dotnet build (no package source), format check, then the C# tests"
bash csharp/check.sh

step "C# package: nuget.yml check, dotnet pack into target/, replay against the local package (no library variable)"
python3 -I csharp/check_nuget_workflow.py --self-test
python3 -I csharp/check_nuget_workflow.py .github/workflows/nuget.yml
bash csharp/pack-check.sh
bash csharp/pack.sh

step "Java jar: Maven metadata and Cargo version (offline)"
python3 -I - <<'PYTHON'
import pathlib
import tomllib
import xml.etree.ElementTree as ET

root = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
def text(path):
    return root.findtext("/".join("m:" + part for part in path.split("/")), namespaces=ns)

version = tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["version"]
assert text("groupId") == "com.ricemath", "Maven groupId"
assert text("artifactId") == "ricemath-gum", "Maven artifactId"
assert text("version") == version, "Maven version must equal Cargo.toml"
for field in ("name", "description", "url", "developers/developer/name", "developers/developer/id",
              "scm/connection", "scm/developerConnection", "scm/url"):
    assert text(field), "Missing Maven Central field: " + field
assert text("url") == "https://ricemath.com", "Maven URL"
licenses = root.findall("m:licenses/m:license", ns)
assert {item.findtext("m:name", namespaces=ns) for item in licenses} == {"MIT", "Apache-2.0"}
assert all(item.findtext("m:url", namespaces=ns) for item in licenses), "Maven license URLs"
assert not root.findall(".//m:dependencies/m:dependency", ns), "Java has no dependencies"
for artifact, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    plugins = root.findall("m:build/m:plugins/m:plugin", ns)
    assert any(item.findtext("m:artifactId", namespaces=ns) == artifact
               and goal in [node.text for node in item.findall(".//m:goal", ns)] for item in plugins), artifact
print("java: Maven Central metadata and Cargo version match")
PYTHON

step "Java jar: bundled library replay with no loader overrides"
require_tool jar
mkdir -p target/java
JAVA_JAR_STAGE=$(mktemp -d target/java/jar.XXXXXX)
mkdir -p "$JAVA_JAR_STAGE/main" "$JAVA_JAR_STAGE/test" "$JAVA_JAR_STAGE/tmp"
mapfile -t java_main < <(find java/src/main/java -name '*.java' | sort)
mapfile -t java_test < <(find java/src/test/java -name '*.java' | sort)
javac --release 22 -Xlint:all,-restricted -Werror -d "$JAVA_JAR_STAGE/main" "${java_main[@]}"
JAVA_PLATFORM=$(python3 -c 'import platform; print({"Linux":"linux", "Darwin":"macos", "Windows":"windows"}[platform.system()] + "-" + {"AMD64":"x86_64", "x86_64":"x86_64", "arm64":"aarch64", "aarch64":"aarch64"}[platform.machine()])')
case "$JAVA_PLATFORM" in
  windows-*) JAVA_LIB=ricemath_gum_capi.dll ;;
  macos-*) JAVA_LIB=libricemath_gum_capi.dylib ;;
  *) JAVA_LIB=libricemath_gum_capi.so ;;
esac
mkdir -p "$JAVA_JAR_STAGE/main/native/$JAVA_PLATFORM" "$JAVA_JAR_STAGE/main/META-INF"
cp "target/release/$JAVA_LIB" "$JAVA_JAR_STAGE/main/native/$JAVA_PLATFORM/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$JAVA_JAR_STAGE/main/META-INF/"
JAVA_JAR="$PWD/$JAVA_JAR_STAGE/ricemath-gum.jar"
jar --create --file "$JAVA_JAR" -C "$JAVA_JAR_STAGE/main" .
javac --release 22 -Xlint:all,-restricted -Werror -cp "$JAVA_JAR" -d "$JAVA_JAR_STAGE/test" "${java_test[@]}"
for java_test_name in CoverageTest ReplayTest ErrorsTest ThreadsTest; do
  env -u RICEMATH_GUM_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    timeout 55 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
    -Djava.io.tmpdir="$PWD/$JAVA_JAR_STAGE/tmp" -cp "$JAVA_JAR:$JAVA_JAR_STAGE/test" "com.ricemath.gum.$java_test_name" jar-loader
done
env -u RICEMATH_GUM_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  timeout 55 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp "$JAVA_JAR:$JAVA_JAR_STAGE/test" com.ricemath.gum.ErrorsTest missing-platform
[ -z "$(find "$JAVA_JAR_STAGE/tmp" -mindepth 1 -print -quit)" ] || fail "Java loader left temporary files after shutdown"
printf 'java: jar replay, missing platform, and shutdown cleanup passed\n'

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-gum-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_gum_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_gum_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "R package: build, install and test (r/)"
for tool in R Rscript; do
  require_tool "$tool"
done
Rscript -e 'library(testthat)' >/dev/null 2>&1 || missing_tool "R package testthat"
bash r/tools/test.sh

step "R package: CRAN source package (same bytes twice, at most 10 MB), install without network, R CMD check --as-cran"
bash tools/check_cran.sh

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
(cd go && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || { echo "fixture differs: $f and tests/fixtures/$(basename "$f")"; exit 1; }
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$OLDPWD/target/golangci-lint-cache}" golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/gum \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

# Every Ada check runs in the gate.
export ADA_BUILD_ROOT="$PWD/target/ada"
ada_tree() {
  python3 - <<'PYADA'
from hashlib import sha256
from pathlib import Path
for path in sorted(Path("ada").rglob("*")):
    if path.is_file():
        print(path, sha256(path.read_bytes()).hexdigest())
PYADA
}
ada_before=$(ada_tree)

step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -u -P ada/ricemath_gum.gpr
else
  missing_tool gprbuild
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  shopt -s globstar nullglob
  ada_src=(ada/**/*.ads ada/**/*.adb)
  shopt -u globstar nullglob
  gnatformat --check --width 75 "${ada_src[@]}"
else
  missing_tool gnatformat
fi

step "Ada: gnatprove level 2 silver on SPARK units"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_gum.gpr -j2 --level=2 --mode=silver \
    --checks-as-errors=on --warnings=error -u ricemath_gum.ads
else
  missing_tool gnatprove
fi

step "Ada: AUnit tests for Float and Long_Float"
if ! command -v gprbuild >/dev/null 2>&1; then
  missing_tool gprbuild
fi
if ! gprls -aP "$(dirname "$(command -v gprbuild)")/../share/gpr" -P aunit >/dev/null 2>&1; then
  missing_tool "AUnit (aunit.gpr)"
fi
nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
timeout 60 target/ada/bin/run_tests

[ "$(ada_tree)" = "$ada_before" ] || { echo "Ada build changed ada/" >&2; exit 1; }

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$'); do
  out="$(podchecker -warnings -warnings "$f" 2>&1)" || { printf '%s\n' "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -qE '\*\*\* (ERROR|WARNING)'; then printf '%s\n' "$out"; exit 1; fi
done

step "Perl: no unexplained no-critic comment (perlcritic runs in tools/lint.sh)"
bad="$(grep -rnE '##[[:space:]]*no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include='Makefile.PL' | grep -vE '## no critic \([A-Za-z:]+\) -- .+' || true)"
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi

step "Perl: perltidy 20260826 -st shows no change"
perl -MPerl::Tidy -e 'exit($Perl::Tidy::VERSION eq "20260826" ? 0 : 1)' || fail "required perltidy version is 20260826"
for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and passes its tests outside the repository"
cpan_src="$(mktemp -d)"
cpan_out="$(mktemp -d)"
cp -R perl/. "$cpan_src/"
(cd "$cpan_src" && perl Makefile.PL && make distcheck && make dist)
test -f "$cpan_src/Math-RiceMath-Gum-v0.1.2.tar.gz" || fail "tarball Math-RiceMath-Gum-v0.1.2.tar.gz missing"
tar -xzf "$cpan_src/Math-RiceMath-Gum-v0.1.2.tar.gz" -C "$cpan_out"
(cd "$cpan_out/Math-RiceMath-Gum-v0.1.2" && perl Makefile.PL && make test)
(cd "$cpan_out/Math-RiceMath-Gum-v0.1.2" && make distmeta >/dev/null && grep -q ricemath-gum META.json)
rm -rf "$cpan_src" "$cpan_out"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-gum-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/forms.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/ricemath_gum_wasm.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual

step "Fortran: binding builds, replays the fixtures and agrees with the C library (fortran/)"
mkdir -p target/fortran
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include fortran/tools/c_reference.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/fortran/c_reference
target/fortran/c_reference > target/fortran/c_reference.tsv
(cd fortran && fpm test --link-flag "-Wl,--whole-archive $OLDPWD/target/release/libricemath_gum_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm" -- "$OLDPWD/tests/fixtures/values.tsv" "$OLDPWD/target/fortran/c_reference.tsv" "$OLDPWD/tests/data/conformity.tsv" "$OLDPWD/tests/data/comparison.tsv")
(cd fortran && fpm run --example example --link-flag "-Wl,--whole-archive $OLDPWD/target/release/libricemath_gum_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm")

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python

step "Python: pyo3 module python/pyo3 (fmt, clippy, build)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --quiet --all-targets --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 -- -D warnings
cargo build --offline --locked $J --quiet --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
rm -rf target/pyo3/module
mkdir -p target/pyo3/module
cargo metadata --offline --locked --no-deps --format-version 1 > target/pyo3/metadata.json
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/module/_native_pyo3.abi3.so

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_GUM_PYO3_DIR="$PWD/target/pyo3/module" RICEMATH_GUM_LIB="$PWD/target/release/libricemath_gum_capi.so" RICEMATH_GUM_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
require_tool maturin
rm -rf target/wheels target/wheel-venv target/wheel-run
mkdir -p target/wheels target/wheel-run
python3 -I tools/python/stage_lib.py
(
  cp -f LICENSE-MIT LICENSE-APACHE NOTICE python/
  cd python
  PYTHONDONTWRITEBYTECODE=1 maturin build --quiet --release --locked --offline --compatibility linux \
    --target-dir "$OLDPWD/target/pyo3" --out "$OLDPWD/target/wheels"
)
WHEELS=(target/wheels/*.whl)
if [ "${#WHEELS[@]}" -ne 1 ] || [ ! -f "${WHEELS[0]}" ]; then fail "expected exactly one wheel in target/wheels"; fi
case "${WHEELS[0]}" in
  target/wheels/pyrmathgum-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "unexpected wheel name ${WHEELS[0]} (expected an abi3 platform wheel)" ;;
esac
WHEEL="$PWD/${WHEELS[0]}"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  python3 -I - "$WHEEL" "$f" <<'PYTHON'
import sys
import zipfile

wheel, name = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(wheel) as z:
    found = [n for n in z.namelist() if n.endswith(".dist-info/licenses/" + name)]
    if len(found) != 1:
        sys.exit(f"wheel: expected one {name} in .dist-info/licenses, found {found}")
    if z.read(found[0]) != open(name, "rb").read():
        sys.exit(f"wheel: {name} differs from the root file")
PYTHON
done
python3 -I - "$WHEEL" <<'PYTHON'
import sys
import zipfile

names = zipfile.ZipFile(sys.argv[1]).namelist()
need = {
    "the pyo3 module": lambda n: n.startswith("pyrmathgum/_native_pyo3.") and n.endswith((".so", ".pyd")),
    "the C library": lambda n: n.startswith("pyrmathgum/_lib/") and "ricemath_gum_capi" in n,
    "the ctypes layer": lambda n: n == "pyrmathgum/_native.py",
    "the functions": lambda n: n == "pyrmathgum/_functions.py",
    "the package": lambda n: n == "pyrmathgum/__init__.py",
}
missing = [what for what, test in need.items() if not any(test(n) for n in names)]
if missing:
    sys.exit(f"{sys.argv[1]} misses {', '.join(missing)}: {sorted(names)}")
PYTHON
python3 -m venv --system-site-packages target/wheel-venv
VENV_PY="$PWD/target/wheel-venv/bin/python"
"$VENV_PY" -m pip install -q --no-deps --no-index "$WHEEL"
(
  cd target/wheel-run
  unset RICEMATH_GUM_LIB RICEMATH_GUM_PYO3_DIR PYTHONPATH
  "$VENV_PY" -I - <<'PYTHON'
import sys

import pyrmathgum

native = pyrmathgum._native_pyo3
if "/wheel-venv/" not in pyrmathgum.__file__:
    sys.exit(f"pyrmathgum loaded from {pyrmathgum.__file__}")
if native is None or "/wheel-venv/" not in native.__file__:
    sys.exit(f"pyrmathgum._native_pyo3 is not the compiled module of the wheel: {native}")
import struct

if (pyrmathgum._backend != "pyo3"
    or "site-packages" not in native.__file__
    or struct.pack("d", pyrmathgum.normal_cdf(0.43)) != struct.pack("d", native.normal_cdf(0.43))
    or pyrmathgum.GumError is not native.GumError):
    sys.exit("import pyrmathgum does not use pyrmathgum._native_pyo3")
PYTHON
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_GUM_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$VENV_PY" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir="$OLDPWD/python" "$OLDPWD/python/tests/test_replay.py"
)

step "Python: keep.rs lists every exported C function (gen_keep.py --check)"
python3 -I tools/gen_keep.py --check

step "Python: free-threaded feature of python/pyo3 compiles (cargo check, normal Python)"
cargo check --offline --locked $J --quiet --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 \
  --no-default-features --features free-threaded

step "Python: source package contents, install with no built C library, replay"
rm -rf target/sdist-out
python3 -I tools/python/check_sdist.py workflows
python3 -I tools/python/check_sdist.py build
bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'PYTHON'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"expected one source package in {sys.argv[1]}: {archives}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
need = {
    "the Rust sources of the root crate": lambda n: n.startswith("src/") and n.endswith(".rs"),
    "the Rust sources of capi/": lambda n: n.startswith("capi/src/") and n.endswith(".rs"),
    "the Rust sources of python/pyo3/": lambda n: n.startswith("python/pyo3/src/") and n.endswith(".rs"),
    "the lock file": lambda n: n == "python/pyo3/Cargo.lock",
    "LICENSE-MIT": lambda n: n == "LICENSE-MIT",
    "LICENSE-APACHE": lambda n: n == "LICENSE-APACHE",
}
missing = [what for what, test in need.items() if not any(test(n) for n in names)]
built = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if missing or built:
    sys.exit(f"source package: misses {missing}; holds built files {built}")
PYTHON
CARGO_NET_OFFLINE=true bash tools/python/sdist_install_check.sh target/sdist-out "$PWD/target/python/fixture_results.tsv"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad="$(grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);' || true)"
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done

step "MATLAB: MEX gateway C lint"
M_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_FLAGS="-std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
gcc $M_FLAGS -fanalyzer -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$M_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- $M_FLAGS -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$M_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-gum-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_gum_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_GUM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "No step: excel/tools/addin.mjs is not present; functions.json check"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
find excel -type f \( -name '*.ts' -o -name '*.js' -o -name '*.mjs' \) -exec awk '
  /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line [@A-Za-z0-9_\/-]+(, ?[@A-Za-z0-9_\/-]+)* -- [^[:space:]].*$/ {
    printf "%s:%d: eslint-disable needs a named rule and -- <reason>\n", FILENAME, FNR
    bad = 1
  }
  END { exit bad }
' {} +
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "No step: excel/manifest.xml is not present; manifest check"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_GUM_WASM="$PWD/target/wasm/ricemath_gum_wasm.wasm" RICEMATH_GUM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "No step: excel/tools/addin.mjs is not present; add-in build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-gum-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-gum-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_gum_capi.a"
# Thread-local operands need GCC runtime support; keep it inside the binaries.
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_gum.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INC="$($XLL_CC -print-sysroot)/include"
if [ ! -f "$XLL_INC/windows.h" ]; then XLL_INC="/usr/x86_64-w64-mingw32/include"; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$XLL_INC"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_gum.xll target/xll/fixture_results.tsv tests/fixtures
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'

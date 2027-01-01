#!/usr/bin/env bash
# CRAN check of the R package (gate step). Nothing is uploaded.
#  1. tools/build_cran.sh twice: same bytes, at most 10 MB.
#  2. configure with no cargo on the PATH stops with a clear text.
#  3. Install in an empty library with HOME and CARGO_HOME empty folders and no network for the
#     build (the cargo and rustc of the box stay on the PATH).
#  4. R CMD check --as-cran --no-manual: no error; only the absent-checkbashisms warning is permitted.
#  5. The built shared library has no undefined symbol exit or _exit (Linux: nm).
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH:$HOME/.local/rlang/bin"
for tool in unshare; do
  command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool" >&2; exit 1; }
done
ROOT="$PWD"
W="$ROOT/target/cran-check"
rm -rf "$W"
mkdir -p "$W/a" "$W/b" "$W/home" "$W/cargo" "$W/lib" "$W/check"

bash tools/build_cran.sh "$W/a" >/dev/null
bash tools/build_cran.sh "$W/b" >/dev/null
PKGFILE="$(cd "$W/a" && ls ricemathgum_*.tar.gz)"
cmp "$W/a/$PKGFILE" "$W/b/$PKGFILE" || { echo "CRAN package differs between two runs" >&2; exit 1; }
[ "$(stat -c %s "$W/a/$PKGFILE")" -le $((10 * 1024 * 1024)) ] || { echo "CRAN package is over 10 MB" >&2; exit 1; }

# 2. No cargo: configure stops with a clear text.
if OUT="$(env -i PATH=/usr/bin:/bin HOME="$W/home" sh r/cran/configure 2>&1)"; then
  echo "configure did not stop without cargo" >&2; exit 1
fi
case "$OUT" in *"'cargo' was not found"*) ;; *) echo "configure text is not clear: $OUT" >&2; exit 1 ;; esac

# 3 and 4. The rustc and cargo of the box, not the rustup proxies (they need HOME).
SYSROOT="$(rustc --print sysroot)"
BOXPATH="$SYSROOT/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.local/rlang/bin"

NONET=()
if unshare -rn true 2>/dev/null; then NONET=(unshare -rn); fi
ISOLATED=(env HOME="$W/home" CARGO_HOME="$W/cargo" PATH="$BOXPATH" CARGO_NET_OFFLINE=true
  RUSTUP_TOOLCHAIN= _R_CHECK_CRAN_INCOMING_REMOTE_=false _R_CHECK_CRAN_INCOMING_=false
  _R_CHECK_FORCE_SUGGESTS_=false _R_CHECK_SYSTEM_CLOCK_=false)

"${ISOLATED[@]}" "${NONET[@]}" R CMD INSTALL --library="$W/lib" "$W/a/$PKGFILE" >"$W/install.log" 2>&1 \
  || { cat "$W/install.log" >&2; exit 1; }
grep -q "configure: using rustc" "$W/install.log" || { echo "configure did not print the rustc version" >&2; exit 1; }

# Accept only the documented missing-checkbashisms warning, and only while it is absent.
check_cran_output() {
  local allow_missing=0
  command -v checkbashisms >/dev/null 2>&1 || allow_missing=1
  awk -v allow_missing="$allow_missing" '
    /^\* / {
      if (warning && explained != 1 && explained != 3) bad = 1
      warning = 0
    }
    /ERROR/ { bad = 1 }
    /^\* checking .*WARNING/ {
      warnings++
      if (!allow_missing || $0 != "* checking top-level files ... WARNING") bad = 1
      warning = 1
      explained = 0
      next
    }
    warning && NF {
      if ($0 == "A complete check needs the " sprintf("%c", 39) "checkbashisms" sprintf("%c", 39) " script." && !explained) explained = 1
      else if (explained == 1 && $0 == "See section ‘Configure and cleanup’ in the ‘Writing R Extensions’") explained = 2
      else if (explained == 2 && $0 == "manual.") explained = 3
      else bad = 1
    }
    /^Status: .*WARNING/ {
      if (!allow_missing || warnings != 1 || $0 !~ /^Status: 1 WARNING(, [0-9]+ NOTEs?)?$/) bad = 1
    }
    END { exit (bad || warnings > 1 || (warning && explained != 1 && explained != 3)) ? 1 : 0 }
  '
}

# Run the complete CRAN check. Validate its captured output without reading a log file.
CHECK_OUTPUT=$(cd "$W/check" && "${ISOLATED[@]}" "${NONET[@]}" R CMD check --as-cran --no-manual "$W/a/$PKGFILE" 2>&1) \
  || { printf '%s\n' "$CHECK_OUTPUT" >&2; exit 1; }
if ! printf '%s\n' "$CHECK_OUTPUT" | check_cran_output; then
  printf '%s\n' "$CHECK_OUTPUT" >&2
  exit 1
fi
# 5. No call to exit or _exit in the shared library (they would end the R session).
SO="$(ls "$W"/lib/ricemathgum/libs/*.so 2>/dev/null | head -n 1)"
[ -n "$SO" ] || { echo "no shared library in the installed package" >&2; exit 1; }
if nm -D --undefined-only "$SO" | awk '$NF ~ /^_?exit(@|$)/ { found = 1 } END { exit !found }'; then
  echo "the shared library calls exit or _exit:" >&2
  nm -D --undefined-only "$SO" | awk '$NF ~ /^_?exit(@|$)/' >&2
  exit 1
fi
printf '%s\n' "$CHECK_OUTPUT" | tail -3
echo "CRAN check: ok"

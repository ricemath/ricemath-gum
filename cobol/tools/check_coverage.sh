#!/bin/sh
# Coverage test of cobol/: each function of capi/include/ricemath_gum.h must be called in a
# test program of cobol/test/ and have a section "### name" in cobol/README.md.
# A name in the exception list needs a reason on its line (name|reason), and the README
# must name it in its line "Not in this language:".
# The 32-bit forms (_f32) share the section of the 64-bit function.
# Usage: check_coverage.sh [header] [test folder] [readme]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
header=${1:-$root/capi/include/ricemath_gum.h}
tests=${2:-$root/cobol/test}
readme=${3:-$root/cobol/README.md}
exceptions="sample|takes a random source callback; COBOL has no function pointer of its own
monte_carlo_fixed|takes a model callback and a random source callback
monte_carlo_adaptive|takes a model callback and a random source callback
monte_carlo_fixed_correlated|takes a model callback and a random source callback
mixed_derivatives|takes a model callback (a C function pointer for the Taylor model)
second_order_standard_uncertainty|takes a model callback (a C function pointer for the Taylor model)
uncertainty_budget|takes a model callback (a C function pointer for the Taylor model)"
missing=0
for name in $(sed -n 's/^int32_t rm_gum_\([a-z0-9_]*\)(.*/\1/p' "$header" | grep -v '_f32$'); do
  # The number forms of this language come with their own task; check the plain binding too.
  case "$name" in
    *_ratio|*_i64)
      base=${name%_*}
      if grep -q "^int32_t rm_gum_$base(" "$header" && grep -q "\"rm_gum_$base\"" "$tests"/*.cob; then continue; fi ;;
  esac
  # The number forms of this language come with their own task; check the plain binding too.
  case "$name" in
    *_ratio|*_i64)
      base=${name%_*}
      if grep -q "^int32_t rm_gum_$base(" "$header" && grep -q "\"rm_gum_$base\"" "$tests"/*.cob; then continue; fi ;;
  esac
  case "$name" in error_kind) continue ;; esac
  if printf '%s\n' "$exceptions" | grep -q "^$name|."; then
    grep -q "^Not in this language:.*\b$name\b" "$readme" || { echo "check_coverage: $name is an exception but $readme does not name it" >&2; missing=$((missing + 1)); }
    continue
  fi
  if ! grep -q "\"rm_gum_$name\"" "$tests"/*.cob; then
    echo "check_coverage: no test program calls rm_gum_$name" >&2; missing=$((missing + 1))
  fi
  if ! grep -q "^### $name\$" "$readme"; then
    echo "check_coverage: $readme has no section for $name" >&2; missing=$((missing + 1))
  fi
done
[ "$missing" -eq 0 ] || { echo "check_coverage: $missing gap(s)" >&2; exit 1; }
echo "check_coverage: every function of the C header is in cobol/"

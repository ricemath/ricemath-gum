"""Generate part 1 MATLAB wrappers and scalar MEX adapters from the C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
# ABI scope of d1a5adb64f7c; later exports belong to later rows.
SCOPE = {
    "normal_cdf",
    "normal_quantile",
    "student_t_cdf",
    "student_t_quantile",
    "coverage_factor",
    "expanded_uncertainty",
    "coverage_probability",
    "type_b_degrees_of_freedom",
    "combined_standard_uncertainty",
    "combined_standard_uncertainty_correlated",
    "combined_standard_uncertainty_covariance",
    "effective_degrees_of_freedom",
    "uniform_open",
    "mc_summary",
    "sample",
    "monte_carlo_fixed",
    "monte_carlo_adaptive",
    "sensitivity_coefficients",
    "mixed_derivatives",
    "coverage_factor_trapezoidal",
    "coverage_probability_trapezoidal",
    "coverage_factor_arcsine",
    "type_b_rectangular",
    "type_b_triangular",
    "type_b_arcsine",
    "type_b_trapezoidal",
    "type_b_curvilinear_trapezoidal",
    "relative_uncertainty_power_model",
    "type_a_covariance_of_means",
    "type_a_correlation",
    "coverage_region_probability",
    "coverage_region_factor",
    "uncertainty_contributions",
    "contribution_shares",
    "output_covariance",
    "output_correlation",
    "type_a_evaluation",
    "gum_validation",
    "mc_multivariate_summary",
    "mc_coverage_region_factor",
    "second_order_standard_uncertainty",
    "uncertainty_budget",
    "monte_carlo_fixed_correlated",
}
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse the in-scope declarations and render every generated file in memory."""
    header = (ROOT / "capi/include/ricemath_gum.h").read_text()
    declarations = dict(re.findall(r"int32_t rm_gum_(\w+)\(([^;]+)\);", header))
    files = {"miss_hit.cfg": "enable: false\n"}
    table, names, skipped = [], [], []
    for name in sorted(SCOPE):
        args = declarations[name].split(", ")
        inputs = args[:-2]
        if name == "gum_validation" or any("*" in a or "_fn" in a for a in inputs):
            skipped.append(name)
            continue
        if declarations[name + "_f32"].split(", ")[-1] != args[-1]:
            msg = f"Changed detail signature: {name}"
            raise ValueError(msg)
        names.append(name)
        table.append(f"static int32_t call_{name}(const mxArray *const *a, mwIndex i, "
                     "int single, void *out, rm_gum_error_detail *detail) {\n")
        for suffix, ctype, branch in (("_f32", "float", "if (single)"),
                                      ("", "double", "else")):
            values = []
            for index, arg in enumerate(inputs):
                kind = arg.split()[0]
                value = f"number(a[{index}], i)"
                if kind == "uint64_t":
                    value = f"word(a[{index}], i)"
                elif kind == "uint32_t":
                    value = f"count(a[{index}], i)"
                elif ctype == "float":
                    value = f"(float){value}"
                values.append(value)
            table.append(f"    {branch} {{ return rm_gum_{name}{suffix}(" +
                         ", ".join([*values, f"({ctype} *)out", "detail"]) + "); }\n")
        table.append("}\n")
        params = [a.split()[-1] for a in inputs]
        help_lines = [f"% {name.upper()} {name.replace('_', ' ').capitalize()}.",
                      f"% Usage: result = ricemath.gum.{name}({', '.join(params)})"]
        for param in params:
            unit = "quantity units" if param in {"u_c", "half_width", "d"} else "dimensionless"
            help_lines.append(f"% Input {param}: real array ({unit}); scalar expansion supported.")
        help_lines += ["% Output: real array, broadcast shape; single if an input is single.",
                       "% Errors: ricemath:gum:<C kind>; message includes C field and reason."]
        files[f"+ricemath/+gum/{name}.m"] = (
            f"function result = {name}(varargin)\n" + "\n".join(help_lines) + "\n" +
            COPYRIGHT + f"    result = ricemath_gum_call('{name}', varargin{{:}});\nend\n")
    table.append("static const binding bindings[] = {\n")
    table.extend(f'    {{"{n}", {len(declarations[n].split(", ")) - 2}, call_{n}}},\n'
                 for n in names)
    table.append("};\n")
    files["ricemath_gum_mex_table.h"] = "/* Generated; do not edit. */\n" + "".join(table)
    for name in ("version",):
        files[f"+ricemath/+gum/{name}.m"] = (
            f"function result = {name}()\n% VERSION Return the C library version string.\n"
            "% Usage: result = ricemath.gum.version(); no inputs or errors.\n" + COPYRIGHT +
            "    result = ricemath_gum_call('version');\nend\n")
    names.append("version")
    return files, names, skipped


def main() -> int:
    """Write generated files or check for changed, missing and stale outputs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        print("\n".join(skipped if options.list_skipped else names))
        return 0
    existing = {str(p.relative_to(DEST)): p.read_text() for p in DEST.rglob("*") if p.is_file()}
    if options.check:
        for name in sorted(files.keys() | existing.keys()):
            if existing.get(name) != files.get(name):
                print("".join(difflib.unified_diff(
                    existing.get(name, "").splitlines(keepends=True),
                    files.get(name, "").splitlines(keepends=True),
                    fromfile=f"actual/{name}", tofile=f"expected/{name}")), end="")
        return int(files != existing)
    for name in existing.keys() - files.keys():
        (DEST / name).unlink()
    for name, content in files.items():
        path = DEST / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

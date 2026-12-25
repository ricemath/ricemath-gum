"""Generate MATLAB wrappers and checked MEX adapters from the C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
# ABI scope of d1a5adb64f7c; later exports belong to later rows.
SCOPE = {
    "combined_standard_uncertainty", "combined_standard_uncertainty_correlated",
    "combined_standard_uncertainty_covariance", "contribution_shares", "coverage_factor",
    "coverage_factor_arcsine", "coverage_factor_trapezoidal", "coverage_probability",
    "coverage_probability_trapezoidal", "coverage_region_factor", "coverage_region_probability",
    "effective_degrees_of_freedom", "expanded_uncertainty", "gum_validation",
    "mc_coverage_region_factor", "mc_multivariate_summary", "mc_summary", "mixed_derivatives",
    "monte_carlo_adaptive", "monte_carlo_fixed", "monte_carlo_fixed_correlated", "normal_cdf",
    "normal_quantile", "output_correlation", "output_covariance",
    "relative_uncertainty_power_model", "sample", "second_order_standard_uncertainty",
    "sensitivity_coefficients", "student_t_cdf", "student_t_quantile", "type_a_correlation",
    "type_a_covariance_of_means", "type_a_evaluation", "type_b_arcsine",
    "type_b_curvilinear_trapezoidal", "type_b_degrees_of_freedom", "type_b_rectangular",
    "type_b_trapezoidal", "type_b_triangular", "uncertainty_budget", "uncertainty_contributions",
    "uniform_open",
    # Conformity and comparison rows.
    "acceptance_limits", "acceptance_limits_guarded", "conformity_decision",
    "conformity_probability", "consensus_dersimonian_laird", "consensus_mandel_paule",
    "consistency_chi_square", "consumer_risk", "degree_of_equivalence",
    "degree_of_equivalence_to_weighted_mean", "en_number", "guard_band_simple",
    "measurement_capability_index", "nonconformance_probability",
    "pairwise_degree_of_equivalence", "producer_risk", "score_class",
    "test_uncertainty_ratio", "z_prime_score", "z_score", "zeta_score",
}
# Scalar functions whose result is a short vector: name -> number of outputs.
RECORD_OUT = {
    "acceptance_limits": 2, "acceptance_limits_guarded": 2, "conformity_decision": 2,
    "consensus_dersimonian_laird": 3, "consensus_mandel_paule": 3,
    "consistency_chi_square": 3, "degree_of_equivalence": 3,
    "degree_of_equivalence_to_weighted_mean": 3, "pairwise_degree_of_equivalence": 3,
    "score_class": 1,
}
# Functions whose C result is an int32 code; conformity_decision also has a probability.
INT_OUT = {"conformity_decision", "score_class"}
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def argument(declaration: str, index: int, ctype: str) -> str:
    """Render a checked scalar read, retaining all 64 bits of random words."""
    kind = declaration.split(maxsplit=1)[0]
    reader = {"uint64_t": "word", "uint32_t": "count", "int32_t": "integer",
              "double": "number"}[kind]
    value = f"{reader}(a[{index}], i)"
    return f"(float){value}" if kind == "double" and ctype in {"float", "REAL"} else value


def pointer_input(name: str, decl: str, state: tuple) -> None:
    """Map a pointer to an input copy or an automatically sized output."""
    params, setup, values, buffers = state
    param = decl.rsplit(maxsplit=1)[-1].lstrip("*")
    mutable, distribution = not decl.startswith("const"), "distribution" in decl
    sizes = {"contributions": "nc", "c": "nx", "covariance": "m*m",
             "correlation": "m*m", "estimate": "m", "x": "ninputs"}
    if mutable and param != "values":
        default = "nmean*nmean+2*nmean" if "correlated" in name else "m*m+nvalues/(m > 0 ? m : 1)"
        setup.append(f"size_t n{param} = {sizes.get(param, default)};")
        setup.append(f"mxArray *b_{param} = numeric(n{param} > 0 ? n{param} : 1, single);")
    else:
        index, stride = len(params), 4 if distribution else 1
        setup.append(f"size_t n{param} = vector_length(a[{index}], {stride});")
        value = f"distributionsSUFFIX(a[{index}], n{param})" if distribution else (
            f"copy_vector(a[{index}], single)")
        setup.append(f"{'DIST *' if distribution else 'mxArray *'}b_{param} = {value};")
        if name == "sample":
            setup.append('if (ndistribution != 1) { invalid("Expected one distribution"); }')
        params.append(param)
    values.append(f"b_{param}" if distribution else f"(REAL *)mxGetData(b_{param})")
    buffers.append((param, distribution, mutable))


def callback_input(name: str, decl: str, param: str, state: tuple) -> None:
    """Map a function pointer to a callback context and its validity check."""
    params, setup, values, _ = state
    index = len(params)
    stride = 10 if name in {"mixed_derivatives", "second_order_standard_uncertainty"} else 2
    setup.append(f"callback ctx_{param} = make_callback(a[{index}], {stride});")
    function = "taylorSUFFIX" if "taylor" in decl else "modelSUFFIX"
    values.append("rng" if param == "rng" else function)
    native = param == "rng" or name.startswith("monte_carlo_")
    extra = f" && !mxIsUint64(a[{index}])" if native else ""
    setup.append(f'if (!mxIsClass(a[{index}], "function_handle"){extra}) '
                 '{ invalid("Expected callback"); }')
    if param == "model" and name.startswith("monte_carlo_"):
        setup.append(f'if (mxIsUint64(a[{index}]) && ctx_model.state > 2) '
                     '{ invalid("Unknown built-in model"); }')
    params.append(param)


def scalar_input(decl: str, param: str, state: tuple) -> None:
    """Map a scalar argument to its checked reader."""
    params, setup, values, _ = state
    index = len(params)
    setup.append(f"scalar(a[{index}]);")
    if decl.startswith(("int32_t", "size_t")):
        reader = "integer" if decl.startswith("int32_t") else "count"
        setup.append(f"{decl.split(maxsplit=1)[0]} {param} = {reader}(a[{index}], 0);")
        values.append(param)
    else:
        value = argument(decl, index, "REAL").replace(", i)", ", 0)")
        values.append(value.replace("(float)", "(REAL)"))
    params.append(param)


def vector_inputs(name: str, args: list[str]) -> tuple:
    """Render slice lengths, owned work buffers and callback contexts from the ABI."""
    state = ([], [], [], [])
    for decl in args[:-2]:
        param = decl.split()[-1].lstrip("*")
        if param.endswith("_ctx"):
            state[2].append(f"&ctx_{param[:-4]}")
        elif param.endswith("_len"):
            state[2].append("n" + param[:-4])
        elif "_fn" in decl:
            callback_input(name, decl, param, state)
        elif "*" in decl:
            pointer_input(name, decl, state)
        else:
            scalar_input(decl, param, state)
    return state


def concrete(text: str, suffix: str, real: str) -> str:
    """Specialize adapter types for one precision."""
    text = text.replace("SUFFIX", suffix).replace("REAL", real)
    return text.replace("DIST", "rm_gum_distribution" + suffix).replace("(double)number", "number")


def vector_result(name: str, out_decl: str, values: list[str], suffix: str, real: str) -> str:
    """Render fixed record storage and copy its named numeric fields."""
    out_size = {"mixed_derivatives": 10, "type_a_evaluation": 4,
                "uncertainty_budget": 5, "gum_validation": 4}.get(name, RECORD_OUT.get(name, 1))
    code = ""
    result_type = "rm_gum_mc_result" if name.endswith("adaptive") else "rm_gum_mc_summary_values"
    record = "mc_summary" in out_decl or "mc_result" in out_decl
    if record:
        code += f"        {result_type}{suffix} result = {{0}};\n"
        out = "&result"
    else:
        code += f"        mxArray *out = numeric({out_size}, single);\n"
        code += "        uint32_t ignored = 0;\n" if "uint32_t" in out_decl else ""
        out = "&ignored" if "uint32_t" in out_decl else f"({real} *)mxGetData(out)"
    code += "        rm_gum_error_detail detail = {0};\n"
    if name in INT_OUT:
        code += "        int32_t code_out = 0;\n"
        extra = ["&code_out"]
        if name == "conformity_decision":
            extra.append(f"(({real} *)mxGetData(out)) + 1")
        call_args = ", ".join([*values, *extra, "&detail"])
        code += f"        int32_t status = rm_gum_{name}{suffix}({call_args});\n"
        return code + f"        (({real} *)mxGetData(out))[0] = ({real})code_out;\n"
    call_args = ", ".join([*values, out, "&detail"])
    code += f"        int32_t status = rm_gum_{name}{suffix}({call_args});\n"
    if record:
        length = 9 if name == "monte_carlo_adaptive" else 6
        code += f"        mxArray *out = numeric({length}, single);\n"
        prefix = "result.summary" if name == "monte_carlo_adaptive" else "result"
        summary_fields = ["mean", "standard_uncertainty", "symmetric_low", "symmetric_high",
                          "shortest_low", "shortest_high"]
        for i, field in enumerate(summary_fields):
            code += f"        (({real} *)mxGetData(out))[{i}] = {prefix}.{field};\n"
        if name == "monte_carlo_adaptive":
            for i, field in enumerate(["trials", "batches", "numerical_tolerance"], 6):
                cast = "" if field == "numerical_tolerance" else f"({real})"
                code += f"        (({real} *)mxGetData(out))[{i}] = {cast}result.{field};\n"
    return code


def is_vector(name: str, args: list[str]) -> bool:
    """Tell whether a function uses an owned-buffer adapter instead of the scalar one."""
    inputs = args[:-2]
    return (name == "gum_validation" or name in RECORD_OUT
            or any("*" in a or "_fn" in a for a in inputs))


def abi_args(name: str, declaration: str) -> list[str]:
    """Split a declaration; the decision code of conformity_decision is a separate output."""
    args = declaration.split(", ")
    return args[:-3] + args[-2:] if name == "conformity_decision" else args


def vector_binding(name: str, args: list[str]) -> tuple[str, list[str]]:
    """Generate owned vector adapters without numerical formulas."""
    params, setup, values, buffers = vector_inputs(name, args)
    fields = [param for param, dist, mutable in buffers if mutable]
    code = (f"static mxArray *vector_{name}(const mxArray *const *a, int single, "
            "rm_gum_error_detail *error_detail) {\n")
    for suffix, real, branch in (("_f32", "float", "if (single)"), ("", "double", "else")):
        lines = "".join("        " + concrete(t, suffix, real) + "\n" for t in setup)
        code += f"    {branch} {{\n" + lines
        arguments = [concrete(v, suffix, real) for v in values]
        code += vector_result(name, args[-2], arguments, suffix, real)
        for param, dist, mutable in buffers:
            if not mutable:
                code += f"        {'mxFree' if dist else 'mxDestroyArray'}(b_{param});\n"
        for param in params:
            if any(f"ctx_{param} =" in t for t in setup):
                code += f"        if (ctx_{param}.failed) {{ status = RM_GUM_INVALID_INPUT; }}\n"
        code += "        detail.code = status;\n        *error_detail = detail;\n"
        code += "".join(f"        mxSetM(b_{f}, (mwSize)n{f});\n" for f in fields)
        if fields:
            keys = ", ".join(f'"{f}"' for f in ["out", *fields])
            code += f"        const char *fields[] = {{{keys}}};\n"
            length = len(fields) + 1
            code += f"        mxArray *record = mxCreateStructMatrix(1, 1, {length}, fields);\n"
            code += '        mxSetField(record, 0, "out", out);\n'
            code += "".join(f'        mxSetField(record, 0, "{f}", b_{f});\n' for f in fields)
            code += "        return record;\n"
        else:
            code += "        return out;\n"
        code += "    }\n"
    return code + "}\n", params


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse the in-scope declarations and render every generated file in memory."""
    header = (ROOT / "capi/include/ricemath_gum.h").read_text()
    declarations = dict(re.findall(r"int32_t rm_gum_(\w+)\(([^;]+)\);", header))
    files = {"miss_hit.cfg": "enable: false\n"}
    table, names, skipped = [], [], []
    for name in sorted(SCOPE):
        args = abi_args(name, declarations[name])
        inputs = args[:-2]
        vector = is_vector(name, args)
        if vector:
            code, params = vector_binding(name, args)
            table.append(code)
        if declarations[name + "_f32"].split(", ")[-1] != args[-1]:
            msg = f"Changed detail signature: {name}"
            raise ValueError(msg)
        names.append(name)
        if not vector:
            table.append(f"static int32_t call_{name}(const mxArray *const *a, mwIndex i, "
                         "int single, void *out, rm_gum_error_detail *detail) {\n")
            for suffix, ctype, branch in (("_f32", "float", "if (single)"),
                                          ("", "double", "else")):
                values = [argument(a, i, ctype) for i, a in enumerate(inputs)]
                table.append(f"    {branch} {{ return rm_gum_{name}{suffix}(" +
                             ", ".join([*values, f"({ctype} *)out", "detail"]) + "); }\n")
            table.append("}\n")
            params = [a.split()[-1] for a in inputs]
        help_lines = [f"% {name.upper()} {name.replace('_', ' ').capitalize()}.",
                      f"% Usage: result = ricemath.gum.{name}({', '.join(params)})"]
        for param in params:
            unit = "quantity units" if param in {"u_c", "half_width", "d"} else "dimensionless"
            kind = "real vector" if vector else f"real array ({unit}); scalar expansion supported"
            help_lines.append(f"% Input {param}: {kind}.")
        help_lines += {"uniform_open": ["% Use uniform_open(bits, 'single') for f32."]}.get(
            name, [])
        if vector:
            help_lines += ["% Slices: real vectors; row-major matrices; no broadcasting.",
                           "% Callbacks: function handles; rng returns a uint64 word.",
                           "% A uint64 rng input selects call-local SplitMix64 with that seed.",
                           "% Monte Carlo uint64 model 0/1/2 selects sum/product/sum of squares.",
                           "% Taylor: 2-by-n duals or 10-by-n jets; return all coefficients.",
                           "% Distributions: 4-by-n columns [a;b;c;kind], as in docs/c-api.md.",
                           "% Mutable buffers are owned copies, returned as named column fields.",
                           "% The out field (or direct result) follows the C record field order.",
                           "% Monte Carlo values set trial count/capacity; work is automatic."]
        help_lines += ["% Precision: single if a numeric input is single, otherwise double.",
                       "% Errors: ricemath:gum:<C kind>; message includes C field and reason.",
                       "% [result, err] returns details on C errors; one output throws."]
        files[f"+ricemath/+gum/{name}.m"] = (
            f"function [result, err] = {name}(varargin)\n" + "\n".join(help_lines) + "\n" +
            COPYRIGHT +
            f"    if nargout > 1\n        [result, err] = ricemath_gum_call('{name}', "
            f"{int(vector)}, varargin{{:}});\n"
            f"    else\n        result = ricemath_gum_call('{name}', "
            f"{int(vector)}, varargin{{:}});\n    end\nend\n")
    table.append("static const binding bindings[] = {\n")
    for n in names:
        args = abi_args(n, declarations[n])
        vector = is_vector(n, args)
        count = len(vector_binding(n, args)[1]) if vector else len(args) - 2
        target = f"NULL, vector_{n}" if vector else f"call_{n}, NULL"
        table.append(f'    {{"{n}", {count}, {target}}},\n')
    table.append("};\n")
    files["ricemath_gum_mex_table.h"] = "/* Generated; do not edit. */\n" + "".join(table)
    for name in ("version",):
        files[f"+ricemath/+gum/{name}.m"] = (
            f"function result = {name}()\n% VERSION Return the C library version string.\n"
            "% Usage: result = ricemath.gum.version(); no inputs or errors.\n"
            + COPYRIGHT
            + "    result = ricemath_gum_call('version', 0);\nend\n"
        )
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
        lines = skipped if options.list_skipped else names
        print("\n".join(lines), end="\n" if lines else "")
        return 0
    existing = {str(p.relative_to(DEST)): p.read_text() for p in DEST.rglob("*") if p.is_file()}
    if options.check:
        for name in sorted(files.keys() | existing.keys()):
            if existing.get(name) != files.get(name):
                diff = "".join(difflib.unified_diff(
                    existing.get(name, "").splitlines(keepends=True),
                    files.get(name, "").splitlines(keepends=True),
                    fromfile=f"actual/{name}", tofile=f"expected/{name}"))
                print(diff or f"--- actual/{name}\n+++ expected/{name}\n", end="")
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

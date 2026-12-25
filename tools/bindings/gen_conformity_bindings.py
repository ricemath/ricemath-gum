"""Append the conformity and comparison functions to the C# and Java bindings.

Run from the repository root: python3 -I tools/bindings/gen_conformity_bindings.py
The text is added once; a second run changes nothing.
"""

from pathlib import Path

MARK = "conformity and comparison functions"
# (c name, parameters, result). Parameter kinds: r real, n real that may be absent,
# v slice of reals, x index, rule, kind. Results: r, r2, r3, cls, dec.
SPECS = [
    ("conformity_probability", "y r,u r,nu r,lower n,upper n", "r", "Probability that the true value is inside the tolerance."),
    ("nonconformance_probability", "y r,u r,nu r,lower n,upper n", "r", "Probability that the true value is outside the tolerance."),
    ("acceptance_limits", "lower r,upper r,u r,min_probability r", "r2", "Acceptance limits for a minimum conformity probability."),
    ("guard_band_simple", "expanded_uncertainty r,multiplier r", "r", "Simple guard band width."),
    ("acceptance_limits_guarded", "lower r,upper r,w r", "r2", "Acceptance limits from a guard band."),
    ("conformity_decision", "y r,u r,lower n,upper n,rule rule,parameter r", "dec", "Conformity decision under a decision rule."),
    ("measurement_capability_index", "lower r,upper r,u r", "r", "Measurement capability index."),
    ("test_uncertainty_ratio", "lower r,upper r,expanded_uncertainty r", "r", "Test uncertainty ratio."),
    ("consumer_risk", "y0 r,u0 r,lower n,upper n,a_lower n,a_upper n,u_m r", "r", "Consumer risk."),
    ("producer_risk", "y0 r,u0 r,lower n,upper n,a_lower n,a_upper n,u_m r", "r", "Producer risk."),
    ("en_number", "x r,expanded_u_x r,x_ref r,expanded_u_ref r", "r", "En number from expanded uncertainties."),
    ("zeta_score", "x r,u_x r,x_ref r,u_ref r", "r", "Zeta score."),
    ("z_score", "x r,assigned r,sigma_pt r", "r", "Z score."),
    ("z_prime_score", "x r,assigned r,sigma_pt r,u_assigned r", "r", "Z prime score."),
    ("score_class", "score r,kind kind", "cls", "Class of a score."),
    ("degree_of_equivalence", "x r,u_x r,x_ref r,u_ref r,covariance r", "r3", "Degree of equivalence: d, u_d and 2 u_d."),
    ("pairwise_degree_of_equivalence", "x_i r,u_i r,x_j r,u_j r", "r3", "Pairwise degree of equivalence: d, u_d and 2 u_d."),
    ("degree_of_equivalence_to_weighted_mean", "values v,uncertainties v,i x", "r3", "Degree of equivalence to the weighted mean: d, u_d and 2 u_d."),
    ("consistency_chi_square", "values v,uncertainties v", "r3", "Consistency chi square: chi square, degrees of freedom and p."),
    ("consensus_dersimonian_laird", "values v,uncertainties v", "r3", "DerSimonian-Laird consensus: mean, its uncertainty and tau squared."),
    ("consensus_mandel_paule", "values v,uncertainties v", "r3", "Mandel-Paule consensus: mean, its uncertainty and tau squared."),
]


def parts(spec: str) -> list[tuple[str, str]]:
    """Return the (name, kind) pairs of a parameter text."""
    return [tuple(p.split()) for p in spec.split(",")]  # type: ignore[misc]


def camel(name: str, first_upper: bool) -> str:
    """Return the camel case form of a snake case name."""
    w = name.split("_")
    return "".join(x.capitalize() for x in w) if first_upper else w[0] + "".join(x.capitalize() for x in w[1:])


def csharp_native(f32: bool) -> str:
    """Return the Native.cs imports of every function for one width."""
    t = "float" if f32 else "double"
    out = []
    for name, spec, res, _ in SPECS:
        args = []
        for p, k in parts(spec):
            if k in "rn":
                args.append(f"{t} {p}")
            elif k == "v":
                args += [f"{t}* {p}", f"nuint {p}_len"]
            elif k == "x":
                args.append(f"nuint {p}")
            else:
                args.append(f"int {p}")
        if res == "cls":
            args.append("int* result")
        elif res == "dec":
            args += ["int* decision", f"{t}* probability"]
        else:
            args.append(f"{t}* result")
        sfx = "_f32" if f32 else ""
        out.append(f'    [LibraryImport(Lib, EntryPoint = "rm_gum_{name}{sfx}")]\n'
                   f'    [UnmanagedCallConv(CallConvs = new[] {{ typeof(CallConvCdecl) }})]\n'
                   f'    internal static partial int {camel(name, True)}{"F32" if f32 else ""}('
                   f'{", ".join(args)}, NativeDetail* detail);\n')
    return "\n".join(out)


def csharp_method(name: str, spec: str, res: str, doc: str, f32: bool) -> str:
    """Return one public C# method."""
    t = "float" if f32 else "double"
    ps = parts(spec)
    sig, call, pre = [], [], []
    for p, k in ps:
        a = camel(p, False)
        if k == "r":
            sig.append(f"{t} {a}"); call.append(a)
        elif k == "n":
            sig.append(f"{t}? {a}"); call.append(f"{a} ?? {t}.NaN")
        elif k == "v":
            sig.append(f"ReadOnlySpan<{t}> {a}"); call += [f"a_{a}", f"(nuint){a}.Length"]
        elif k == "x":
            sig.append(f"int {a}"); call.append(f"(nuint){a}")
        elif k == "rule":
            sig.append(f"ConformityRule {a}"); call.append(f"(int){a}")
        else:
            sig.append(f"ScoreKind {a}"); call.append(f"(int){a}")
    ret = {"r": t, "r2": f"({t}, {t})", "r3": f"({t}, {t}, {t})", "cls": "ScoreRating", "dec": f"(Decision Decision, {t} Probability)"}[res]
    n = camel(name, True)
    decl = {"r": f"{t} result = default;", "cls": "int result = default;", "dec": f"int decision = default;\n        {t} probability = default;",
            "r2": f"{t}* result = stackalloc {t}[2];", "r3": f"{t}* result = stackalloc {t}[3];"}[res]
    outarg = {"r": "&result", "cls": "&result", "dec": "&decision, &probability", "r2": "result", "r3": "result"}[res]
    ret_expr = {"r": "result", "cls": "(ScoreRating)result", "dec": "(decision == 0 ? Decision.Accept : Decision.Reject, probability)",
                "r2": "(result[0], result[1])", "r3": "(result[0], result[1], result[2])"}[res]
    spans = [camel(p, False) for p, k in ps if k == "v"]
    body = f"int status = Native.{n}{'F32' if f32 else ''}({', '.join(call)}, {outarg}, &detail);\n" \
           "Errors.Check(status, in detail, null);"
    indent = "        "
    for s in reversed(spans):
        body = (f"fixed ({t}* p_{s} = {s})\n{{\n    {t} d_{s} = default;\n    {t}* a_{s} = p_{s} != null ? p_{s} : &d_{s};\n"
                + "\n".join("    " + ln for ln in body.splitlines()) + "\n}")
    body = "\n".join(indent + ln if ln else ln for ln in body.splitlines())
    summary = doc if not f32 else ""
    return (f"    /// <summary>{summary}</summary>\n    public static unsafe {ret} {n}({', '.join(sig)})\n    {{\n"
            f"        {decl}\n        NativeDetail detail = default;\n{body}\n        return {ret_expr};\n    }}\n")


CS_ENUMS = """    /// <summary>The decision rule of <c>ConformityDecision</c>: simple acceptance, guard band (parameter w) or minimum probability (parameter p).</summary>
    public enum ConformityRule
    {
        /// <summary>The value SimpleAcceptance.</summary>
        SimpleAcceptance = 0,
        /// <summary>The value GuardBand.</summary>
        GuardBand = 1,
        /// <summary>The value MinProbability.</summary>
        MinProbability = 2,
    }

    /// <summary>The kind of a laboratory comparison score.</summary>
    public enum ScoreKind
    {
        /// <summary>The value En.</summary>
        En = 0,
        /// <summary>The value Zeta.</summary>
        Zeta = 1,
        /// <summary>The value Z.</summary>
        Z = 2,
        /// <summary>The value ZPrime.</summary>
        ZPrime = 3,
    }

    /// <summary>The class of a score.</summary>
    public enum ScoreRating
    {
        /// <summary>The value Satisfactory.</summary>
        Satisfactory = 0,
        /// <summary>The value Questionable.</summary>
        Questionable = 1,
        /// <summary>The value Unsatisfactory.</summary>
        Unsatisfactory = 2,
    }

    /// <summary>A conformity decision.</summary>
    public enum Decision
    {
        /// <summary>The value Accept.</summary>
        Accept = 0,
        /// <summary>The value Reject.</summary>
        Reject = 1,
    }
"""


def java_method(name: str, spec: str, res: str, doc: str, f32: bool) -> str:
    """Return one public Java method."""
    t = "float" if f32 else "double"
    box = "Float" if f32 else "Double"
    lay = "JAVA_FLOAT" if f32 else "JAVA_DOUBLE"
    size = 4 if f32 else 8
    ps = parts(spec)
    sig, call, sg, pre, docs = [], [], "", [], []
    for p, k in ps:
        a = camel(p, False)
        if k == "r":
            sig.append(f"final {t} {a}"); call.append(a); sg += "f" if f32 else "d"; docs.append(a)
        elif k == "n":
            sig.append(f"final {box} {a}"); call.append(f"{a} == null ? {box}.NaN : {a}"); sg += "f" if f32 else "d"; docs.append(a)
        elif k == "v":
            sig.append(f"final {t}[] {a}"); pre.append(f"final MemorySegment _{a} = Native.in(_arena, {a});")
            call += [f"_{a}", f"(long) {a}.length"]; sg += "pl"; docs.append(a)
        elif k == "x":
            sig.append(f"final long {a}"); call.append(a); sg += "l"; docs.append(a)
        elif k == "rule":
            sig.append(f"final Rule {a}"); call.append(f"{a}.ordinal()"); sg += "i"; docs.append(a)
        else:
            sig.append(f"final Kind {a}"); call.append(f"{a}.ordinal()"); sg += "i"; docs.append(a)
    ret = {"r": t, "r2": f"{t}[]", "r3": f"{t}[]", "cls": "ScoreClass", "dec": "ConformityDecision" + ("F32" if f32 else "")}[res]
    n = camel(name, False)
    nbytes = {"r": size, "r2": 2 * size, "r3": 3 * size, "cls": 4, "dec": 4}[res]
    outs = "_out"
    pre.append(f"final MemorySegment _out = Native.bytes(_arena, {nbytes});")
    if res == "dec":
        pre.append(f"final MemorySegment _prob = Native.bytes(_arena, {size});")
        outs = "_out, _prob"; sg += "p"
    sg += "pp"
    rd = {"r": f"_out.get(ValueLayout.{lay}, 0)",
          "r2": f"new {t}[] {{_out.getAtIndex(ValueLayout.{lay}, 0), _out.getAtIndex(ValueLayout.{lay}, 1)}}",
          "r3": f"new {t}[] {{_out.getAtIndex(ValueLayout.{lay}, 0), _out.getAtIndex(ValueLayout.{lay}, 1), _out.getAtIndex(ValueLayout.{lay}, 2)}}",
          "cls": "ScoreClass.values()[_out.get(ValueLayout.JAVA_INT, 0)]",
          "dec": f"new ConformityDecision{'F32' if f32 else ''}(_out.get(ValueLayout.JAVA_INT, 0) == 0, _prob.get(ValueLayout.{lay}, 0))"}[res]
    sfx = "_f32" if f32 else ""
    lines = [f"    /**\n     * {doc}\n     *"]
    lines += [f"     * @param {a} the input {a}" for a in docs]
    lines += ["     * @return the result", "     * @throws GumException when the library rejects the input", "     */"]
    lines.append(f"    public static {ret} {n}({', '.join(sig)}) {{")
    lines.append("        try (Arena _arena = Arena.ofConfined()) {")
    lines.append("            final MemorySegment _detail = Native.detail(_arena);")
    lines += ["            " + x for x in pre]
    lines.append(f'            final int _status = Native.call("rm_gum_{name}{sfx}", "{sg}", {", ".join(call)}, {outs}, _detail);')
    lines.append("            Native.check(_status, _detail);")
    lines.append(f"            return {rd};")
    lines += ["        }", "    }", ""]
    return "\n".join(lines)


JAVA_TYPES = """    /** The decision rule of {@code conformityDecision}: simple acceptance, guard band (parameter w) or minimum probability (parameter p). */
    public enum Rule { SIMPLE_ACCEPTANCE, GUARD_BAND, MIN_PROBABILITY }

    /** The kind of a laboratory comparison score. */
    public enum Kind { EN, ZETA, Z, Z_PRIME }

    /** The class of a score. */
    public enum ScoreRating { SATISFACTORY, QUESTIONABLE, UNSATISFACTORY }

    /** A conformity decision with its conformity probability. */
    public record ConformityDecision(boolean accept, double probability) { }

    /** A conformity decision with its conformity probability, 32-bit form. */
    public record ConformityDecisionF32(boolean accept, float probability) { }

"""


def append(path: str, text: str) -> None:
    """Insert text before the last closing brace of a file, once."""
    p = Path(path)
    s = p.read_text(encoding="utf-8")
    if MARK in s:
        return
    i = s.rstrip().rfind("}")
    p.write_text(s[:i] + "    // " + MARK + "\n" + text + s[i:], encoding="utf-8")


def main() -> None:
    """Write the C# and Java additions."""
    append("csharp/src/Native.cs", csharp_native(False) + "\n" + csharp_native(True))
    cs = [CS_ENUMS]
    java = [JAVA_TYPES]
    for name, spec, res, doc in SPECS:
        for f32 in (False, True):
            cs.append(csharp_method(name, spec, res, doc, f32))
            java.append(java_method(name, spec, res, doc, f32))
    append("csharp/src/Gum.cs", "\n".join(cs))
    append("java/src/main/java/com/ricemath/gum/Gum.java", "\n".join(java))


if __name__ == "__main__":
    main()

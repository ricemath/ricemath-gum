"""Attach audited Go contracts without copying the Rust precision promise."""

import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODULES = (
    "budget",
    "combine",
    "coverage",
    "dual",
    "jet",
    "normal",
    "student_t",
    "second_order",
    "sampling",
    "summary",
    "monte_carlo",
    "welch",
    "scalar",
    "gum",
    "errors",
)


def outputs() -> dict[Path, str]:
    """Generate local metadata; preserve handwritten domains."""
    core = runpy.run_path(str(ROOT / "tools/gen_capi.py"))["core_contract"]
    contracts = {}
    for module in MODULES[:12]:
        source = (ROOT / f"src/{module}.rs").read_text()
        for name in re.findall(r"^pub fn (\w+)", source, re.MULTILINE):
            contract = core("rm_gum_" + name)
            go = "".join(part.title() for part in name.split("_"))
            if name in ("mc_summary", "gum_validation"):
                go = "New" + go
            if contract:
                lines = contract.splitlines()
                contracts[go] = (
                    lines[1].removeprefix(" * "),
                    lines[3].removeprefix(" * "),
                )
    result = {}
    for module in MODULES:
        path = ROOT / f"go/{module}.go"
        source = path.read_text()
        source = re.sub(
            (
                "(?m)^// SVERIF contract \\(generated\\):\\n(?:^//[^\\n]*\\n)*?(?="
                "^(?:func|type|var|const) )"
            ),
            "",
            source,
        )
        pattern = r"(?m)^(func (?:\([^\n]+?\) )?|type |var |const )([A-Z]\w*)"

        def attach(match: re.Match[str], module: str = module) -> str:
            name = match[2]
            contract, citation = contracts.get(
                name,
                (
                    (
                        f"Contract: {module}.go enclosing type and member "
                        "descriptions; units follow that type."
                    ),
                    "Citation: project-defined API/algebra; source: "
                    + module
                    + ".go; locator: declaration; read: direct.",
                ),
            )
            contract = "Contract: " + contract.removeprefix("Contract: ")
            example = (
                "Example_sverifNumerical"
                if name in contracts
                else "Example_sverifHelpers"
            )
            docs = [
                "SVERIF contract (generated):",
                contract,
                citation,
                "Precision: arithmetic in T; Go math uses float64 then converts to T;",
                "the Student t solver uses float64. No Rust libm bit-identity claim.",
                f"Example: {example} in sverif_examples_test.go (float32 and float64).",
            ]
            return "".join("// " + line + "\n" for line in docs) + match[0]

        result[path] = re.sub(pattern, attach, source)
    path = ROOT / "go/cgo/gumcgo.go"
    source = path.read_text()
    source = re.sub(
        r"(?m)^// SVERIF contract \(generated\):\n(?:^//[^\n]*\n)*?(?=^func )",
        "",
        source,
    )

    def attach_cgo(match: re.Match[str]) -> str:
        name = match[1].removesuffix("F32")
        contract, citation = contracts.get(
            name,
            (
                (
                    "Contract: docs/c-api.md and the enclosing Go signature; inpu"
                    "t/output units follow the model."
                ),
                (
                    "Citation: project-defined callback adapter; locator: declara"
                    "tion; read: direct."
                ),
            ),
        )
        return (
            "// SVERIF contract (generated):\n// Contract: "
            + contract.removeprefix("Contract: ")
            + "\n// "
            + citation
            + "\n// Precision: core C f64, or core C f32 for F32 entry points.\n"
            "// Example: cgo/gumcgo_test.go "
            "TestFixtureAgreementF64/F32 and TestCallbackPanics; "
            "caller buffers and callbacks.\n" + match[0]
        )

    result[path] = re.sub(r"(?m)^func ([A-Z]\w*)", attach_cgo, source)
    return result

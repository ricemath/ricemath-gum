"""Write fortran/src/ricemath_gum.f90 from capi/include/ricemath_gum.h (standard library only).

Run from the repository root: python3 -I fortran/tools/gen_binding.py [--check]
"""

import re
import sys
from pathlib import Path

CALLBACKS = (
    "rm_gum_model_fn",
    "rm_gum_model_fn_f32",
    "rm_gum_taylor_fn",
    "rm_gum_taylor_fn_f32",
    "rm_gum_random_fn",
)
CONSTANTS = [
    "RM_GUM_OK",
    "RM_GUM_INVALID_INPUT",
    "RM_GUM_NO_VALUE",
    "RM_GUM_NO_CONVERGENCE",
    "RM_GUM_NULL_POINTER",
    "RM_GUM_PANIC",
    "RM_GUM_UNKNOWN_ERROR",
    "RM_GUM_DIST_NORMAL",
    "RM_GUM_DIST_RECTANGULAR",
    "RM_GUM_DIST_TRIANGULAR",
    "RM_GUM_DIST_ARCSINE",
    "RM_GUM_DIST_STUDENT_T",
    "RM_GUM_MAX_INPUTS",
]
KINDS = {"double": "c_double", "float": "c_float"}
# Functions whose out argument is an array of two or three reals.
ARRAY_OUT = (
    "acceptance_limits",
    "acceptance_limits_guarded",
    "degree_of_equivalence",
    "pairwise_degree_of_equivalence",
    "degree_of_equivalence_to_weighted_mean",
    "consistency_chi_square",
    "consensus_dersimonian_laird",
    "consensus_mandel_paule",
)


def _real_decl(k: str, nm: str, ptr: str | None, const: str | None, *, is_array: bool) -> str:
    """Return the declaration of a real dummy argument of kind k."""
    if not ptr:
        return f"real({k}), value :: {nm}"
    if const:
        return f"real({k}), intent(in) :: {nm}(*)"
    if is_array:
        return f"real({k}), intent(inout) :: {nm}(*)"
    return f"real({k}), intent(out) :: {nm}"


def _one_decl(ty: str, nm: str, ptr: str | None, const: str | None, *, is_array: bool) -> str:
    """Return the declaration of one dummy argument."""
    fixed = {
        "void": f"type(c_ptr), value :: {nm}",
        "size_t": f"integer(c_size_t), value :: {nm}",
        "uint64_t": f"integer(c_int64_t), value :: {nm}",
        "int32_t": "integer(c_int32_t), " + (f"intent(out) :: {nm}" if ptr else f"value :: {nm}"),
        "uint32_t": "integer(c_int32_t), " + (f"intent(out) :: {nm}" if ptr else f"value :: {nm}"),
    }
    if nm == "detail":
        return "type(rm_gum_error_detail), intent(inout) :: detail"
    if ty in CALLBACKS:
        return f"type(c_funptr), value :: {nm}"
    if ty in fixed:
        return fixed[ty]
    if ty in KINDS:
        return _real_decl(KINDS[ty], nm, ptr, const, is_array=is_array)
    if ty.startswith("rm_gum_distribution"):
        return f"type({ty}), intent(in) :: {nm}" + ("(*)" if nm == "inputs" else "")
    if ty.startswith("rm_gum_mc_"):
        return f"type({ty}), intent(out) :: {nm}"
    raise ValueError(nm)


def declare(params: list[str], fn: str = "") -> tuple[list[str], list[str]]:
    """Return the dummy argument names and their declarations."""
    names, lines = [], []
    for i, p in enumerate(params):
        text = re.sub(r"\s+", " ", p.replace("*", "* ")).strip()
        const, ty, ptr, nm = re.match(r"(const )?(\w+) (\* )?(\w+)$", text).groups()
        nxt = params[i + 1] if i + 1 < len(params) else ""
        is_array = bool(ptr) and re.search(rf"\b{nm}_len$", nxt) is not None
        short = fn.removeprefix("rm_gum_").removesuffix("_f32")
        if nm == "out" and ty in KINDS and short in ARRAY_OUT:
            is_array = True
        names.append(nm)
        try:
            lines.append(_one_decl(ty, nm, ptr, const, is_array=is_array))
        except ValueError:
            raise ValueError(p) from None
    return names, lines


def _types_text(values: dict[str, int]) -> list[str]:
    """Return the lines of the module head, the constants and the derived types."""
    o = [
        "! Fortran binding of the C library (capi/include/ricemath_gum.h), through iso_c_binding.",
        "! Written by fortran/tools/gen_binding.py: do not edit by hand.",
        "! Each C function has a generic name gum_<name>. The kind of the real arguments picks the",
        "! 64-bit function or the 32-bit function (C name ending in _f32).",
        "! A function returns a status: 0 is success; gum_error_kind reads the kind of a failure.",
        "module ricemath_gum",
        "  use, intrinsic :: iso_c_binding",
        "  implicit none",
        "  public",
    ]
    o += [f"  integer(c_int32_t), parameter :: {n} = {values[n]}_c_int32_t" for n in CONSTANTS]
    o += [
        "",
        "  type, bind(c) :: rm_gum_error_detail",
        "    integer(c_int32_t) :: code",
        "    integer(c_int32_t) :: set",
        "    integer(c_int64_t) :: expected",
        "    integer(c_int64_t) :: found",
        "    integer(c_int64_t) :: index",
        "    real(c_double) :: expected_value",
        "    real(c_double) :: found_value",
        "    character(kind=c_char) :: field(32)",
        "    character(kind=c_char) :: reason(128)",
        "  end type rm_gum_error_detail",
    ]
    for s, k in (("", "c_double"), ("_f32", "c_float")):
        o += [
            f"  type, bind(c) :: rm_gum_distribution{s}",
            f"    real({k}) :: a, b, c",
            "    integer(c_int32_t) :: kind",
            f"  end type rm_gum_distribution{s}",
            f"  type, bind(c) :: rm_gum_mc_summary_values{s}",
            f"    real({k}) :: mean, standard_uncertainty, symmetric_low, symmetric_high",
            f"    real({k}) :: shortest_low, shortest_high",
            f"  end type rm_gum_mc_summary_values{s}",
            f"  type, bind(c) :: rm_gum_mc_result{s}",
            f"    type(rm_gum_mc_summary_values{s}) :: summary",
            "    integer(c_int64_t) :: trials, batches",
            f"    real({k}) :: numerical_tolerance",
            f"  end type rm_gum_mc_result{s}",
        ]
    return o


def _plain_interface() -> list[str]:
    """Return the interface block of the three functions with fixed text."""
    return [
        "",
        "  interface",
        '    function rm_gum_error_kind(code) bind(c, name="rm_gum_error_kind") result(kind)',
        "      import :: c_int32_t",
        "      integer(c_int32_t), value :: code",
        "      integer(c_int32_t) :: kind",
        "    end function rm_gum_error_kind",
        (
            "    function rm_gum_error_kind_name(code) "
            'bind(c, name="rm_gum_error_kind_name") result(p)'
        ),
        "      import :: c_int32_t, c_ptr",
        "      integer(c_int32_t), value :: code",
        "      type(c_ptr) :: p",
        "    end function rm_gum_error_kind_name",
        '    function rm_gum_version() bind(c, name="rm_gum_version") result(p)',
        "      import :: c_ptr",
        "      type(c_ptr) :: p",
        "    end function rm_gum_version",
        "  end interface",
    ]


def _function_interface(fn: str, params: str) -> list[str]:
    """Return the lines of the interface of one C function."""
    names, lines = declare([x.strip() for x in params.split(",")], fn)
    sp = "c_" + fn.removeprefix("rm_gum_")
    derived = sorted({t for ln in lines for t in re.findall(r"type\((rm_\w+)\)", ln)})
    imports = ["c_int32_t", "c_int64_t", "c_size_t", "c_double", "c_float", "c_funptr"]
    imports.append("c_ptr")
    rows = [", ".join(names[i : i + 6]) for i in range(0, len(names), 6)]
    o = [
        f"    function {sp}( &",
        "      " + ", &\n      ".join(rows) + ") &",
        f'      bind(c, name="{fn}") result(status)',
        "      import :: " + ", ".join(imports),
    ]
    o += [f"      import :: {t}" for t in derived]
    o += ["      " + ln for ln in lines]
    o += ["      integer(c_int32_t) :: status", f"    end function {sp}"]
    return o


def build(header: str) -> str:
    """Return the text of the Fortran module."""
    protos = [
        p
        for p in re.findall(r"^int32_t (rm_gum_\w+)\((.*)\);$", header, re.MULTILINE)
        if p[0] != "rm_gum_error_kind"
        # The forms of this language come with its own task; an orphan stays an error.
        and not any(p[0].endswith(s) and f"{p[0][:-len(s)]}(" in header for s in ("_ratio", "_i64"))
        # The forms of this language come with its own task; an orphan stays an error.
        and not any(p[0].endswith(s) and f"{p[0][:-len(s)]}(" in header for s in ("_ratio", "_i64"))
    ]
    values = {n: int(v) for n, v in re.findall(r"#define (RM_GUM_\w+) (\d+)", header)}
    o = _types_text(values) + _plain_interface()
    base: dict[str, list[tuple[str, str]]] = {}
    for fn, params in protos:
        base.setdefault(fn.removesuffix("_f32"), []).append((fn, params))
    for b, group in base.items():
        generic = "gum_" + b.removeprefix("rm_gum_")
        o.append(f"  interface {generic}")
        for fn, params in group:
            o += _function_interface(fn, params)
        o.append(f"  end interface {generic}")
    o.append(TAIL)
    return "\n".join(o)


TAIL = """
contains

  ! Copy a C string that ends in a zero byte into a Fortran string.
  function gum_cstring(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [4096])
    n = 0
    do while (n < 4096)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    s = gum_detail_text(a(1:n))
  end function gum_cstring

  ! The version of the C library.
  function gum_version() result(s)
    character(len=:), allocatable :: s
    s = gum_cstring(rm_gum_version())
  end function gum_version

  ! The kind of a status code (see the RM_GUM_ constants); 0 is success.
  function gum_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = rm_gum_error_kind(code)
  end function gum_error_kind

  ! The name of the kind of a status code, for example invalid_input.
  function gum_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = gum_cstring(rm_gum_error_kind_name(code))
  end function gum_error_kind_name

  ! A text field of the error detail (the field or reason) as a Fortran string.
  function gum_detail_text(chars) result(s)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: s
    integer :: n, i
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function gum_detail_text

end module ricemath_gum
"""


def main() -> int:
    """Write the binding, or with --check compare it with the file."""
    text = build(Path("capi/include/ricemath_gum.h").read_text(encoding="utf-8")) + "\n"
    target = Path("fortran/src/ricemath_gum.f90")
    if "--check" in sys.argv:
        return 0 if target.read_text(encoding="utf-8") == text else 1
    target.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

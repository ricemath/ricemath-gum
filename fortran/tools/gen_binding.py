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


def declare(params: list[str]) -> tuple[list[str], list[str]]:
    """Return the dummy argument names and their declarations."""
    names, lines = [], []
    for i, p in enumerate(params):
        text = re.sub(r"\s+", " ", p.replace("*", "* ")).strip()
        const, ty, ptr, nm = re.match(r"(const )?(\w+) (\* )?(\w+)$", text).groups()
        nxt = params[i + 1] if i + 1 < len(params) else ""
        is_array = bool(ptr) and re.search(rf"\b{nm}_len$", nxt) is not None
        names.append(nm)
        if nm == "detail":
            lines.append("type(rm_gum_error_detail), intent(inout) :: detail")
        elif ty in CALLBACKS:
            lines.append(f"type(c_funptr), value :: {nm}")
        elif ty == "void":
            lines.append(f"type(c_ptr), value :: {nm}")
        elif ty == "size_t":
            lines.append(f"integer(c_size_t), value :: {nm}")
        elif ty == "uint32_t":
            lines.append(
                f"integer(c_int32_t), intent(out) :: {nm}" if ptr else f"integer(c_int32_t), value :: {nm}"
            )
        elif ty == "uint64_t":
            lines.append(f"integer(c_int64_t), value :: {nm}")
        elif ty in KINDS:
            k = KINDS[ty]
            if not ptr:
                lines.append(f"real({k}), value :: {nm}")
            elif const:
                lines.append(f"real({k}), intent(in) :: {nm}(*)")
            elif is_array:
                lines.append(f"real({k}), intent(inout) :: {nm}(*)")
            else:
                lines.append(f"real({k}), intent(out) :: {nm}")
        elif ty.startswith("rm_gum_distribution"):
            lines.append(f"type({ty}), intent(in) :: {nm}" + ("(*)" if nm == "inputs" else ""))
        elif ty.startswith("rm_gum_mc_"):
            lines.append(f"type({ty}), intent(out) :: {nm}")
        else:
            raise ValueError(p)
    return names, lines


def build(header: str) -> str:
    """Return the text of the Fortran module."""
    protos = [
        p for p in re.findall(r"^int32_t (rm_gum_\w+)\((.*)\);$", header, re.M) if p[0] != "rm_gum_error_kind"
    ]
    values = {n: int(v) for n, v in re.findall(r"#define (RM_GUM_\w+) (\d+)", header)}
    o: list[str] = []
    w = o.append
    w("! Fortran binding of the C library (capi/include/ricemath_gum.h), through iso_c_binding.")
    w("! Written by fortran/tools/gen_binding.py: do not edit by hand.")
    w("! Each C function has a generic name gum_<name>. The kind of the real arguments picks the")
    w("! 64-bit function or the 32-bit function (C name ending in _f32).")
    w("! A function returns a status: 0 is success; gum_error_kind reads the kind of a failure.")
    w("module ricemath_gum")
    w("  use, intrinsic :: iso_c_binding")
    w("  implicit none")
    w("  public")
    for n in CONSTANTS:
        w(f"  integer(c_int32_t), parameter :: {n} = {values[n]}_c_int32_t")
    w("")
    w("  type, bind(c) :: rm_gum_error_detail")
    w("    integer(c_int32_t) :: code")
    w("    integer(c_int32_t) :: set")
    w("    integer(c_int64_t) :: expected")
    w("    integer(c_int64_t) :: found")
    w("    integer(c_int64_t) :: index")
    w("    real(c_double) :: expected_value")
    w("    real(c_double) :: found_value")
    w("    character(kind=c_char) :: field(32)")
    w("    character(kind=c_char) :: reason(128)")
    w("  end type rm_gum_error_detail")
    for s, k in (("", "c_double"), ("_f32", "c_float")):
        w(f"  type, bind(c) :: rm_gum_distribution{s}")
        w(f"    real({k}) :: a, b, c")
        w("    integer(c_int32_t) :: kind")
        w(f"  end type rm_gum_distribution{s}")
        w(f"  type, bind(c) :: rm_gum_mc_summary_values{s}")
        w(f"    real({k}) :: mean, standard_uncertainty, symmetric_low, symmetric_high")
        w(f"    real({k}) :: shortest_low, shortest_high")
        w(f"  end type rm_gum_mc_summary_values{s}")
        w(f"  type, bind(c) :: rm_gum_mc_result{s}")
        w(f"    type(rm_gum_mc_summary_values{s}) :: summary")
        w("    integer(c_int64_t) :: trials, batches")
        w(f"    real({k}) :: numerical_tolerance")
        w(f"  end type rm_gum_mc_result{s}")
    w("")
    w("  interface")
    w('    function rm_gum_error_kind(code) bind(c, name="rm_gum_error_kind") result(kind)')
    w("      import :: c_int32_t")
    w("      integer(c_int32_t), value :: code")
    w("      integer(c_int32_t) :: kind")
    w("    end function rm_gum_error_kind")
    w('    function rm_gum_error_kind_name(code) bind(c, name="rm_gum_error_kind_name") result(p)')
    w("      import :: c_int32_t, c_ptr")
    w("      integer(c_int32_t), value :: code")
    w("      type(c_ptr) :: p")
    w("    end function rm_gum_error_kind_name")
    w('    function rm_gum_version() bind(c, name="rm_gum_version") result(p)')
    w("      import :: c_ptr")
    w("      type(c_ptr) :: p")
    w("    end function rm_gum_version")
    w("  end interface")
    base: dict[str, list[tuple[str, str]]] = {}
    for fn, params in protos:
        base.setdefault(fn.removesuffix("_f32"), []).append((fn, params))
    for b, group in base.items():
        generic = "gum_" + b.removeprefix("rm_gum_")
        w(f"  interface {generic}")
        for fn, params in group:
            names, lines = declare([x.strip() for x in params.split(",")])
            sp = "c_" + fn.removeprefix("rm_gum_")
            derived = sorted({t for ln in lines for t in re.findall(r"type\((rm_\w+)\)", ln)})
            imports = ["c_int32_t", "c_int64_t", "c_size_t", "c_double", "c_float", "c_funptr", "c_ptr"]
            rows = [", ".join(names[i : i + 6]) for i in range(0, len(names), 6)]
            w(f"    function {sp}( &")
            w("      " + ", &\n      ".join(rows) + ") &")
            w(f'      bind(c, name="{fn}") result(status)')
            w("      import :: " + ", ".join(imports))
            for t in derived:
                w(f"      import :: {t}")
            for ln in lines:
                w("      " + ln)
            w("      integer(c_int32_t) :: status")
            w(f"    end function {sp}")
        w(f"  end interface {generic}")
    w(TAIL)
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
    text = build(Path("capi/include/ricemath_gum.h").read_text(encoding="utf-8")) + "\n"
    target = Path("fortran/src/ricemath_gum.f90")
    if "--check" in sys.argv:
        return 0 if target.read_text(encoding="utf-8") == text else 1
    target.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

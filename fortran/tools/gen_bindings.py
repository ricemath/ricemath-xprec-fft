"""Build the ISO C declarations from the repository C header."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TYPES = {
    "double": "real(c_double)",
    "float": "real(c_float)",
    "int64_t": "integer(c_int64_t)",
    "rm_ratio": "type(ratio)",
    "size_t": "integer(c_size_t)",
    "uint64_t": "integer(c_int64_t)",
    "int32_t": "integer(c_int32_t)",
    "uint8_t": "character(kind=c_char)",
    "rm_xprecfft_double": "type(dd)",
    "rm_xprecfft_complex": "type(cx)",
    "rm_xprecfft_variance": "type(complex_variance)",
    "rm_xprecfft_std_dev": "type(sample_std_dev)",
    "rm_xprecfft_detail": "type(error_detail)",
    "rm_xprecfft_polar_uncertainty": "type(polar_uncertainty)",
}
ARRAYS = {
    "x",
    "a",
    "b",
    "y",
    "h",
    "std_dev",
    "std_dev_a",
    "std_dev_b",
    "out",
    "variance",
    "scratch",
}
header = (ROOT / "capi/include/ricemath_xprec_fft.h").read_text()
lines = [
    "! Generated from the repository C header by fortran/tools/gen_bindings.py.",
    "! Every call returns a status. See README.md for errors and examples.",
    "module ricemath_xprec_fft_c",
    "  use, intrinsic :: iso_c_binding",
    "  implicit none",
]
for name, value in (
    ("success", 0),
    ("invalid_input", 1),
    ("length_error", 2),
    ("overflow", 3),
    ("null_pointer", 4),
    ("internal_error", 5),
):
    lines.append(f"  integer(c_int32_t), parameter :: {name} = {value}")
for fields, cname in re.findall(r"typedef struct \{(.*?)\} (\w+);", header, re.DOTALL):
    name = TYPES[cname][5:-1]
    lines += [f"  type, bind(c) :: {name}"]
    for ctype, field, count in re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", fields):
        init = (
            "c_null_char" if ctype == "uint8_t" else ("0.0_c_double" if ctype == "double" else "0")
        )
        if ctype.startswith("rm_"):
            init = TYPES[ctype][5:-1] + "()"
        lines.append(
            f"    {TYPES[ctype]} :: {field}" + (f"({count})" if count else "") + f" = {init}"
        )
    lines.append("  end type")
lines.append("  interface")
for name, args in re.findall(r"int32_t rm_xprecfft_(\w+)\((.*?)\);", header):
    params = []
    declarations = []
    array_call = any("_len" in a for a in args.split(",")) and not name.endswith("scratch_len")
    for arg in args.split(","):
        match = re.fullmatch(r"\s*(const )?(\w+)\s*(\*)?\s*(\w+)\s*", arg)
        if match is None:
            message = f"Unsupported C argument: {arg}"
            raise SystemExit(message)
        const, ctype, pointer, param = match.groups()
        params.append(param)
        attrs = ", value" if not pointer else (", intent(in)" if const else ", intent(inout)")
        arr = "(*)" if pointer and array_call and param in ARRAYS else ""
        declarations.append(f"      {TYPES[ctype]}{attrs} :: {param}{arr}")
    # Keep free-form source lines below the standard limit.
    lines += [
        f"    !> C {name}: returns status and leaves results unchanged on error.",
        "!> See README.md for its rule, units, and tested examples.",
        f"    function c_{name}( &",
        "      "
        + ", &\n      ".join(params)
        + f') bind(c, name="rm_xprecfft_{name}") result(status)',
        "      import",
        "      integer(c_int32_t) :: status",
        *declarations,
        "    end function",
    ]
lines += ["  end interface", "end module", ""]
output = "\n".join(lines)
path = ROOT / "fortran/src/ricemath_xprec_fft_c.f90"
if "--check" in sys.argv:
    if path.read_text() != output:
        message = "Fortran declarations differ from the C header"
        raise SystemExit(message)
else:
    path.write_text(output)

"""Generate the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]

With no option the files under matlab/generated/ are written. ``--check`` builds them in
memory and fails with a diff when a file differs or is stale.
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_xprec_fft.h"
OUT = ROOT / "matlab" / "generated"
PKG = OUT / "+ricemath" / "+xprecfft"
PREFIX = "rm_xprecfft_"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
KINDS = ["invalid_input", "length", "overflow", "null_pointer", "internal"]
SCALARS = {"double": "real", "uint64_t": "uint", "size_t": "uint", "int32_t": "int"}

DOCS = {
    "new": "Build a double-double number from a high and a low part.",
    "from": "Build a double-double number from one real number.",
    "hi": "Return the high part of a double-double number.",
    "lo": "Return the low part of a double-double number.",
    "is_finite": "Tell whether a double-double number is finite (1) or not (0).",
    "add": "Add two double-double numbers.",
    "sub": "Subtract two double-double numbers.",
    "mul": "Multiply two double-double numbers.",
    "div": "Divide two double-double numbers.",
    "neg": "Negate a double-double number.",
    "sqrt": "Return the square root of a double-double number.",
    "unit": "Return the root of unity exp(2*pi*i*k/n) as a double-double complex.",
    "fft_scratch_len": "Return the scratch length (complex elements) for an FFT of size n.",
    "convolve_scratch_len": "Return the scratch length for a convolution of sizes n and m.",
    "czt_scratch_len": "Return the scratch length for a chirp z-transform.",
    "deconvolve_scratch_len": "Return the scratch length for a deconvolution of size n.",
    "amplitude_phase_uncertainty": "Return the amplitude and phase uncertainty of a complex value.",
}
UNITS = {"k": "index", "n": "count", "m": "count", "count": "count"}


def read_header() -> tuple[dict, list]:
    """Return the struct definitions and the function declarations of the header."""
    text = HEADER.read_text()
    structs = {}
    for body, name in re.findall(r"typedef struct \{(.*?)\} (\w+);", text, re.DOTALL):
        fields = []
        for line in body.strip().splitlines():
            match = re.fullmatch(r"\s*(\w+) (\w+);", line)
            if match:
                fields.append((match.group(2), match.group(1)))
        structs[name] = fields
    funcs = []
    for ret, name, params in re.findall(r"^(\w+) (rm_xprecfft_\w+)\((.*)\);$", text, re.MULTILINE):
        funcs.append((name[len(PREFIX) :], ret, [p.strip() for p in params.split(",")]))
    return structs, funcs


def parse_param(text: str) -> tuple[str, bool, str]:
    """Return (type, is_pointer, name) of one parameter."""
    match = re.fullmatch(r"(?:const )?(\w+)( \*)? ?(\w+)", text)
    if not match:
        raise ValueError(text)
    return match.group(1), match.group(2) is not None, match.group(3)


def leaves(structs: dict, ctype: str) -> list:
    """Return the leaf paths of a type: [] for a scalar, else lists of field names."""
    if ctype in SCALARS:
        return [[]]
    paths = []
    for field, ftype in structs[ctype]:
        paths += [[field, *sub] for sub in leaves(structs, ftype)]
    return paths


def init_text(structs: dict, ctype: str, counter: list) -> str:
    """Return the C initializer of a value that reads from in[]."""
    if ctype in SCALARS:
        index = counter[0]
        counter[0] += 1
        if SCALARS[ctype] == "uint":
            return f"({ctype})in[{index}]"
        return f"in[{index}]"
    parts = [init_text(structs, ftype, counter) for _, ftype in structs[ctype]]
    return "{ " + ", ".join(parts) + " }"


def bind(structs: dict, funcs: list) -> tuple[list, list]:
    """Split the functions into bound ones and skipped ones (name, reason)."""
    bound, skipped = [], []
    for name, _ret, raw in funcs:
        params = [parse_param(p) for p in raw if p]
        reason = None
        if any(pname.endswith(("_len", "_count")) for _, _, pname in params):
            reason = "slice argument"
        elif params[-1][2] != "detail" or params[-2][2] != "out":
            reason = "extra output pointer"
        elif any(ptr for _, ptr, pname in params if pname not in ("out", "detail")):
            reason = "pointer argument"
        if reason:
            skipped.append((name, reason))
            continue
        bound.append((name, params[:-2], params[-2][0]))
    del structs
    return bound, skipped


def describe(structs: dict, ctype: str) -> str:
    """Return the MATLAB description of an input type."""
    kind = SCALARS.get(ctype)
    if kind == "uint":
        return "non-negative integer array (at most 2^53)"
    if kind:
        return "real array"
    fields = ", ".join(f.replace("_", "") for f, _ in structs[ctype])
    return f"struct with fields {fields}"


def indent(lines: list) -> str:
    """Return a function file: the first and last line flush, the others by four spaces."""
    body = [("    " + line).rstrip() for line in lines[1:-1]]
    return "\n".join([lines[0], *body, lines[-1]]) + "\n"


def wrapper(structs: dict, name: str, params: list, out_type: str) -> str:
    """Return the text of one MATLAB wrapper."""
    names = ", ".join(p[2] for p in params)
    lines = [
        f"function out = {name}({names})",
        f"% {name.upper()}  {DOCS.get(name, 'Call the C function ' + PREFIX + name + '.')}",
        "%",
        f"%   out = ricemath.xprecfft.{name}({names})",
        "%",
        "% Inputs:",
    ]
    for ctype, _ptr, pname in params:
        unit = UNITS.get(pname, "unitless")
        lines.append(f"%   {pname} - {describe(structs, ctype)} ({unit}).")
    lines.append("%     Scalars broadcast; the shape of the result is the shape of the arrays.")
    lines.append("% Outputs:")
    if out_type in SCALARS:
        lines.append("%   out - real array with the shape of the inputs.")
    else:
        lines.append(f"%   out - {describe(structs, out_type)}; each field has the input shape.")
    lines += [
        "% Errors:",
        "%   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is",
        "%   invalid_input, length, overflow, null_pointer or internal.",
        "%",
        f"% {COPYRIGHT}",
        f"out = ricemath_xprecfft_call('{name}'{', ' if names else ''}{names});",
        "end",
    ]
    return indent(lines)


def command_wrapper(name: str, text: str) -> str:
    """Return a wrapper for a gateway command (version, functions)."""
    lines = [
        f"function out = {name}()",
        f"% {name.upper()}  {text}",
        "%",
        f"%   out = ricemath.xprecfft.{name}()",
        "%",
        "% Outputs:",
        "%   out - the gateway answer.",
        "%",
        f"% {COPYRIGHT}",
        f"out = ricemath_xprecfft_call('{name}');",
        "end",
    ]
    return indent(lines)


def call_function(structs: dict, name: str, params: list, out_type: str) -> str:
    """Return the C wrapper that the gateway table calls."""
    counter = [0]
    decls = []
    for ctype, _ptr, pname in params:
        decls.append(f"    {ctype} {pname} = {init_text(structs, ctype, counter)};")
    out_c = out_type
    zero = "0" if out_type in SCALARS else "{ 0 }"
    args = "".join(f"{p[2]}, " for p in params)
    stores = []
    for index, path in enumerate(leaves(structs, out_type)):
        node = out_type
        for field in path:
            node = dict(structs[node])[field]
        cast = "" if node == "double" else "(double)"
        stores.append(f"        out[{index}] = {cast}result{''.join('.' + f for f in path)};")
    return "\n".join(
        [
            f"static int32_t rm_call_{name}(const double *in, double *out,",
            "    rm_xprecfft_detail *detail)",
            "{",
            *decls,
            f"    {out_c} result = {zero};",
            f"    const int32_t status = {PREFIX}{name}({args}&result, detail);",
            "    if (status == 0) {",
            *stores,
            "    }",
            "    return status;",
            "}",
        ]
    )


def in_leaves(structs: dict, params: list) -> list:
    """Return the table text of the input leaves."""
    rows = []
    for arg, (ctype, _ptr, _pname) in enumerate(params):
        for path in leaves(structs, ctype):
            node = ctype
            for field in path:
                node = dict(structs[node])[field]
            kind = SCALARS[node]
            group = f'"{path[0]}"' if len(path) == 2 else "NULL"
            field = f'"{path[-1]}"' if path else "NULL"
            rows.append(f"    {{ {arg}, {group}, {field}, {int(kind == 'uint')} }},")
    return rows


def out_leaves(structs: dict, out_type: str) -> list:
    """Return the table text of the output leaves."""
    rows = []
    for path in leaves(structs, out_type):
        group = f'"{path[0]}"' if len(path) == 2 else "NULL"
        field = f'"{path[-1]}"' if path else "NULL"
        rows.append(f"    {{ {group}, {field} }},")
    return rows


def table(structs: dict, bound: list) -> str:
    """Return the gateway table header."""
    version = re.search(r'^version = "(.*)"$', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    out = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "/* Included by mex_core.c after the types rm_leaf_in, rm_leaf_out and rm_entry. */",
        "#ifndef RICEMATH_XPRECFFT_MEX_TABLE_H",
        "#define RICEMATH_XPRECFFT_MEX_TABLE_H",
        f'#define RM_MEX_VERSION "{version.group(1) if version else "unknown"}"',
        "",
    ]
    for name, params, out_type in bound:
        out.append(call_function(structs, name, params, out_type))
        out.append("")
        out.append(f"static const rm_leaf_in rm_in_{name}[] = {{")
        out += in_leaves(structs, params)
        out.append("};")
        out.append(f"static const rm_leaf_out rm_out_{name}[] = {{")
        out += out_leaves(structs, out_type)
        out += ["};", ""]
    out.append("static const rm_entry rm_table[] = {")
    for name, params, out_type in bound:
        n_in = len(in_leaves(structs, params))
        n_out = len(out_leaves(structs, out_type))
        out.append(
            f'    {{ "{name}", {len(params)}, {n_in}, {n_out}, rm_in_{name}, rm_out_{name}, '
            f"rm_call_{name} }},"
        )
    out += ["};", "#define RM_TABLE_LEN (sizeof rm_table / sizeof rm_table[0])", "#endif", ""]
    return "\n".join(out)


def build() -> dict:
    """Return every generated file as {path: text}."""
    structs, funcs = read_header()
    bound, _skipped = bind(structs, funcs)
    files = {OUT / "ricemath_xprecfft_mex_table.h": table(structs, bound)}
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    for name, params, out_type in bound:
        files[PKG / f"{name}.m"] = wrapper(structs, name, params, out_type)
    files[PKG / "version.m"] = command_wrapper("version", "Return the version of the library.")
    files[PKG / "functions.m"] = command_wrapper("functions", "List the bound C functions.")
    return files


def main(argv: list) -> int:
    """Run the command line."""
    structs, funcs = read_header()
    bound, skipped = bind(structs, funcs)
    mode = argv[1] if len(argv) > 1 else "--write"
    if mode == "--list":
        print("\n".join(name for name, _p, _o in bound))
    elif mode == "--list-skipped":
        print("\n".join(f"{name}\t{reason}" for name, reason in skipped))
    elif mode == "--check":
        files = build()
        bad = False
        for path, text in sorted(files.items()):
            old = path.read_text() if path.exists() else ""
            if old != text:
                bad = True
                rel = path.relative_to(ROOT)
                sys.stdout.writelines(
                    difflib.unified_diff(
                        old.splitlines(keepends=True),
                        text.splitlines(keepends=True),
                        f"a/{rel}",
                        f"b/{rel}",
                    )
                )
        for path in sorted(PKG.glob("*.m")):
            if path not in files:
                bad = True
                print(f"stale file: {path.relative_to(ROOT)}")
        return 1 if bad else 0
    elif mode == "--write":
        for path, text in build().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

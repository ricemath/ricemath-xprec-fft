# Language coverage

Each language folder must have each function of the C header `capi/include/ricemath_xprec_fft.h`.
`tools/check_language_functions.py` reads the function names from that header and compares them
with the source of `go/`, `python/`, `wasm/`, `r/`, `perl/`, `java/`, `csharp/`, `ada/`, `fortran/`,
`matlab/`, `excel/`, `excel-xll/` and `cobol/`. The tool reads source files, not README files.
Only for `cobol/` a README counts: a COBOL program calls the C function directly, and the page
documents the call.

The tool removes the prefix of the header. It ignores case and `_`. It removes the endings
`_f32`, `_with`, `_batch` and `_detail`. A name with an uncertainty (`fft_u`) is compared apart:
the language must have `fftU`, `fft_propagate` or a like name. The four `*_scratch_len` functions
give a work length. A user does not call them, so the tool does not check them.
The header has no `_f32` function today, so no language needs a `*_f32` line.

The table lists each exception. A line with a reason that says "not written yet" fails the check.
A line for a function that the language has also fails the check.

| Language | Function | Other name or reason |
|---|---|---|
| java | new | `create` |
| ada | new | `New_Double` |
| ada | add | operator `"+"` |
| ada | sub | operators `"-"` |
| ada | mul | operator `"*"` |
| ada | div | operator `"/"` |
| ada | neg | operator `"-"` with one argument |
| ada | amplitude_phase_uncertainty | no Ada call: the package has no polar uncertainty. Use the C function. |
| perl | is_finite | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | add | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | sub | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | mul | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | div | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | neg | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | sqrt | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | amplitude_phase_uncertainty | no Perl call: the binding has no polar uncertainty. Use the C function. |
| excel | new | a cell holds one f64: there is no double-double value in a sheet |
| excel | add | a cell holds one f64: there is no double-double value in a sheet |
| excel | sub | a cell holds one f64: there is no double-double value in a sheet |
| excel | mul | a cell holds one f64: there is no double-double value in a sheet |
| excel | div | a cell holds one f64: there is no double-double value in a sheet |
| excel | neg | a cell holds one f64: there is no double-double value in a sheet |
| excel | sqrt | a cell holds one f64: there is no double-double value in a sheet |
| excel | amplitude_phase_uncertainty | no sheet function: the add-in has no polar uncertainty. Use the C function. |
| excel-xll | new | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | is_finite | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | sub | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | mul | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | div | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | neg | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | sqrt | a cell holds one f64: there is no double-double value in a sheet |
| excel-xll | amplitude_phase_uncertainty | no sheet function: the add-in has no polar uncertainty. Use the C function. |

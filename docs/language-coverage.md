# Language coverage

Each language folder must have each function of the C header `capi/include/ricemath_xprec_fft.h`.
`tools/check_language_functions.py` reads the function names from that header and compares them
with the source of `go/`, `python/`, `wasm/`, `r/`, `perl/`, `java/`, `csharp/`, `ada/`, `fortran/`,
`matlab/`, `excel/`, `excel-xll/` and `cobol/`. The tool reads source files, not README files.
Only for `cobol/` a README counts: a COBOL program calls the C function directly, and the page
documents the call.

The tool removes the prefix of the header. It ignores case and `_`. A name with an ending
`_u`, `_propagate` or `_f32` can have a like name in a language, for example `fftU`.
The `*_scratch_len` functions and the status helpers are not checked.

The table lists each exception. A reason such as "not written yet" fails the check.
A line for a function that the language has also fails the check.
A function that is not written yet is in `tools/language_gaps.txt`. That list only becomes shorter.
The list is empty today.

| language | function | reason |
|---|---|---|
| ada | add | operator `"+"` |
| ada | sub | operators `"-"` |
| ada | mul | operator `"*"` |
| ada | div | operator `"/"` |
| ada | neg | operator `"-"` with one argument |
| ada | amplitude_phase_uncertainty | no Ada call: the package has no polar uncertainty. Use the C function. |
| perl | is_finite | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | add | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | mul | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | div | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | neg | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | sqrt | no scalar call: the Perl binding has list transforms only. Use the C function. |
| perl | amplitude_phase_uncertainty | no Perl call: the binding has no polar uncertainty. Use the C function. |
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
| wasm | sub | the name is `ddSub` |
| wasm | div | the name is `ddDiv` |
| wasm | neg | the name is `ddNeg` |
| wasm | czt_f32 | the forms of this language come with its own task. |
| wasm | czt_ratio | the forms of this language come with its own task. |
| wasm | czt_i64 | the forms of this language come with its own task. |
| wasm | deconvolve_f32 | the forms of this language come with its own task. |
| python | czt_f32 | the forms of this language come with its own task. |
| python | czt_ratio | the forms of this language come with its own task. |
| python | czt_i64 | the forms of this language come with its own task. |
| python | deconvolve_f32 | the forms of this language come with its own task. |
| go | czt_f32 | the forms of this language come with its own task. |
| go | czt_ratio | the forms of this language come with its own task. |
| go | czt_i64 | the forms of this language come with its own task. |
| go | deconvolve_f32 | the forms of this language come with its own task. |
| ada | czt_f32 | the forms of this language come with its own task. |
| ada | czt_ratio | the forms of this language come with its own task. |
| ada | czt_i64 | the forms of this language come with its own task. |
| ada | deconvolve_f32 | the forms of this language come with its own task. |
| r | czt_f32 | the forms of this language come with its own task. |
| r | czt_ratio | the forms of this language come with its own task. |
| r | czt_i64 | the forms of this language come with its own task. |
| r | deconvolve_f32 | the forms of this language come with its own task. |
| java | czt_f32 | the forms of this language come with its own task. |
| java | czt_ratio | the forms of this language come with its own task. |
| java | czt_i64 | the forms of this language come with its own task. |
| java | deconvolve_f32 | the forms of this language come with its own task. |
| csharp | czt_f32 | the forms of this language come with its own task. |
| csharp | czt_ratio | the forms of this language come with its own task. |
| csharp | czt_i64 | the forms of this language come with its own task. |
| csharp | deconvolve_f32 | the forms of this language come with its own task. |
| fortran | czt_f32 | the forms of this language come with its own task. |
| fortran | czt_ratio | the forms of this language come with its own task. |
| fortran | czt_i64 | the forms of this language come with its own task. |
| fortran | deconvolve_f32 | the forms of this language come with its own task. |
| cobol | czt_f32 | the forms of this language come with its own task. |
| cobol | czt_ratio | the forms of this language come with its own task. |
| cobol | czt_i64 | the forms of this language come with its own task. |
| cobol | deconvolve_f32 | the forms of this language come with its own task. |
| perl | czt_f32 | the forms of this language come with its own task. |
| perl | czt_ratio | the forms of this language come with its own task. |
| perl | czt_i64 | the forms of this language come with its own task. |
| perl | deconvolve_f32 | the forms of this language come with its own task. |
| matlab | czt_f32 | the forms of this language come with its own task. |
| matlab | czt_ratio | the forms of this language come with its own task. |
| matlab | czt_i64 | the forms of this language come with its own task. |
| matlab | deconvolve_f32 | the forms of this language come with its own task. |
| excel | czt_f32 | the forms of this language come with its own task. |
| excel | czt_ratio | the forms of this language come with its own task. |
| excel | czt_i64 | the forms of this language come with its own task. |
| excel | deconvolve_f32 | the forms of this language come with its own task. |
| excel-xll | czt_f32 | the forms of this language come with its own task. |
| excel-xll | czt_ratio | the forms of this language come with its own task. |
| excel-xll | czt_i64 | the forms of this language come with its own task. |
| excel-xll | deconvolve_f32 | the forms of this language come with its own task. |

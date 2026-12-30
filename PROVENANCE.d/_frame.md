# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Dekker 1971, Knuth volume 2, Joldes, Muller and Popescu 2017, Bluestein 1970, as recalled (`read: none`). The crate `twofloat` (MIT OR Apache-2.0) may be read after its licence file is checked.

`read: none` means that no text of the source was read for the seed.

## Not permitted

FFTW (quad precision) and every other GPL or LGPL code: do not read, run or copy it. The QD library: its licence is not checked, so do not read it.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | documentation, not copied | used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-23 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
<!-- parts -->

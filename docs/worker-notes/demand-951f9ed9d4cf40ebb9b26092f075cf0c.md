Plan: add go/README.md + go/doc.go package comment (module ricemath.com/xprecfft), ada package data fields, and a gate-guarded test reading them.
Why: Go users import ricemath.com/NAME; Ada index needs fixed author fields.
Guard: read files at run time via CARGO_MANIFEST_DIR; skip with message if folder absent.
- gate run started; Go doc example fixed to Unit(0,1)

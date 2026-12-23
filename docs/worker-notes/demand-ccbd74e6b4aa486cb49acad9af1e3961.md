Plan: add 12 UDFs (irfft, fft_u, rfft_u, 2 scratch lens, convolve(_u), czt(_u), deconvolve(_u)) to excel-xll/src/udf_list.h and xll.c.
Add excel-xll/tests/replay.c: reads results file, replays R lines through the UDF pointers; harness.c calls it.
UDFs take doubles only, so replay compares rows whose input low parts are all zero (exact rule), by hi bits; others are counted as skipped.
- 2026-12-23T14:18:58Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-ccbd74e6b4aa486cb49acad9af1e3961.md, excel-xll/src/udf_list.h.
- 2026-12-23T14:20:28Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-ccbd74e6b4aa486cb49acad9af1e3961.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c.

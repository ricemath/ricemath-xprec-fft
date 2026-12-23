Plan: add 12 UDFs (irfft, fft_u, rfft_u, 2 scratch lens, convolve(_u), czt(_u), deconvolve(_u)) to excel-xll/src/udf_list.h and xll.c.
Add excel-xll/tests/replay.c: reads results file, replays R lines through the UDF pointers; harness.c calls it.
UDFs take doubles only, so replay compares rows whose input low parts are all zero (exact rule), by hi bits; others are counted as skipped.

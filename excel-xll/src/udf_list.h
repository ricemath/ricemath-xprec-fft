/* One line for each UDF: XLL_UDF(C function, Excel id, shape, type text, argument names, help).
 * The C export is rm_xprecfft_<C function>. The Excel name is XPRECFFT.<id>.
 * The type text: result Q, B is a double, Q is a value or range, $ is thread safe. */
XLL_UDF(unit, "UNIT", UNIT, "QBB$", "k,n",
        "Cosine and sine of 2 pi k / n as double-double pairs: one row of cosine high, cosine low, sine high, sine low.")
XLL_UDF(fft_scratch_len, "FFT_SCRATCH_LEN", SIZE, "QB$", "n",
        "Length of the scratch space that a transform of n points needs, as a count of complex items.")
XLL_UDF(fft, "FFT", FFT, "QQBBB$", "x,direction,out,scratch",
        "Fourier transform of complex samples (x row by row as re, im pairs; direction -1 or 1; out and scratch are counts of complex items). Gives a column of re, im values.")
XLL_UDF(rfft, "RFFT", RFFT, "QQBB$", "x,out,scratch",
        "Fourier transform of real samples (x row by row; out and scratch are counts of complex items). Gives a column of re, im values.")

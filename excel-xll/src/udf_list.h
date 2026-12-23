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
XLL_UDF(irfft, "IRFFT", IRFFT, "QQBB$", "x,out,scratch",
        "Inverse Fourier transform to real samples (x row by row as re, im pairs; out and scratch are counts of items). Gives a column of out real values.")
XLL_UDF(fft_u, "FFT_U", FFTU, "QQBQBBB$", "x,direction,std_dev,out,variance,scratch",
        "Fourier transform with uncertainty (std_dev row by row as re, im pairs; out, variance and scratch are counts of items). Gives a column: out re, im values, then variance re, im, cov values.")
XLL_UDF(rfft_u, "RFFT_U", RFFTU, "QQQBBB$", "x,std_dev,out,variance,scratch",
        "Fourier transform of real samples with uncertainty (std_dev row by row as re, im pairs; out, variance and scratch are counts of items). Gives a column: out re, im values, then variance re, im, cov values.")
XLL_UDF(convolve_scratch_len, "CONVOLVE_SCRATCH_LEN", SIZE2, "QBB$", "n,m",
        "Length of the scratch space that the product of n and m samples needs, as a count of complex items.")
XLL_UDF(czt_scratch_len, "CZT_SCRATCH_LEN", SIZE2, "QBB$", "n,count",
        "Length of the scratch space that a chirp transform of n samples to count points needs, as a count of complex items.")
XLL_UDF(convolve, "CONVOLVE", CONVOLVE, "QQQBB$", "a,b,out,scratch",
        "Convolution of two real series (row by row; out is a count of items, scratch a count of complex items). Gives a column of out real values.")
XLL_UDF(convolve_u, "CONVOLVE_U", CONVOLVEU, "QQQQQBBB$", "a,b,std_dev_a,std_dev_b,out,variance,scratch",
        "Convolution of two real series with uncertainty (std_dev_a and std_dev_b are real values row by row; out, variance and scratch are counts of items). Gives a column: out real values, then variance values.")
XLL_UDF(czt, "CZT", CZT, "QQBBBB$", "x,start,step,out,scratch",
        "Chirp transform of complex samples (x row by row as re, im pairs; start and step in turns; out and scratch are counts of complex items). Gives a column of re, im values.")
XLL_UDF(czt_u, "CZT_U", CZTU, "QQBBQBBB$", "x,start,step,std_dev,out,variance,scratch",
        "Chirp transform with uncertainty (std_dev row by row as re, im pairs; start and step in turns; out, variance and scratch are counts of items). Gives a column: out re, im values, then variance re, im, cov values.")
XLL_UDF(deconvolve_scratch_len, "DECONVOLVE_SCRATCH_LEN", SIZE, "QB$", "n",
        "Length of the scratch space that the quotient of n samples needs, as a count of complex items.")
XLL_UDF(deconvolve, "DECONVOLVE", DECONVOLVE, "QQQBB$", "y,h,out,scratch",
        "Deconvolution of two real series (row by row; out is a count of items, scratch a count of complex items). Gives a column: out real values, then the scale factor.")
XLL_UDF(deconvolve_u, "DECONVOLVE_U", DECONVOLVEU, "QQQQBBB$", "y,h,std_dev,out,variance,scratch",
        "Deconvolution with uncertainty (std_dev is real values row by row; out, variance and scratch are counts of items). Gives a column: out real values, variance values, then the scale factor.")

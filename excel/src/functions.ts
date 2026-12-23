import { call, engine, excelError } from "./engine.ts";

/** Checks that `v` is a whole number in 0..2^53 and gives it as a bigint. */
function wholeBig(v: number, name: string): bigint {
  if (!Number.isFinite(v) || !Number.isInteger(v) || v < 0 || v > Number.MAX_SAFE_INTEGER) {
    throw excelError("#NUM!", "invalid input " + name + ": whole number from 0 to 2^53 needed");
  }
  return BigInt(v);
}

/** Checks that `v` is a whole number in 0..2^32 and gives it. */
function wholeInt(v: number, name: string): number {
  if (!Number.isFinite(v) || !Number.isInteger(v) || v < 0 || v > 4294967295) {
    throw excelError("#NUM!", "invalid input " + name + ": whole number from 0 to 2^32 needed");
  }
  return v;
}

/** Flattens a range row by row. */
function flat(range: number[][]): number[] {
  return range.flat();
}

/** Gives a list of numbers as a column. */
function column(values: ArrayLike<number>): number[][] {
  return Array.from(values, (v) => [v]);
}

/**
 * Cosine and sine of 2 pi k / n as double-double pairs.
 * @customfunction UNIT
 * @param k Index of the point, a whole number from 0 to 2^53.
 * @param n Number of points on the circle, a whole number from 1 to 2^53.
 * @returns One row: cosine high, cosine low, sine high, sine low.
 */
export function unit(k: number, n: number): number[][] {
  return call(() => [engine().f64.unit(wholeBig(k, "k"), wholeBig(n, "n"))]);
}

/**
 * Length of the scratch space that a transform of n points needs.
 * @customfunction FFT_SCRATCH_LEN
 * @param n Number of complex samples, a whole number from 0 to 2^32.
 * @returns Number of doubles.
 */
export function fftScratchLen(n: number): number {
  return call(() => engine().f64.fftScratchLen(wholeInt(n, "n")));
}

/**
 * Fourier transform of complex samples.
 * @customfunction FFT
 * @param x Range of samples, row by row as re, im pairs.
 * @param direction -1 for the forward transform, 1 for the inverse sign.
 * @returns A column of re, im values of the spectrum.
 */
export function fft(x: number[][], direction: number): number[][] {
  return call(() => {
    if (direction !== -1 && direction !== 1) {
      throw excelError("#NUM!", "invalid input direction: -1 or 1 needed");
    }
    return column(engine().f64.fft(flat(x), direction));
  });
}

/**
 * Fourier transform of real samples.
 * @customfunction RFFT
 * @param x Range of real samples, row by row.
 * @returns A column of re, im values of the half spectrum.
 */
export function rfft(x: number[][]): number[][] {
  return call(() => column(engine().f64.rfft(flat(x))));
}

/** Makes the value and variance lists of a result into one column: values, then variances. */
function withVariance(r: { value: ArrayLike<number>; variance: ArrayLike<number> }): number[][] {
  return column([...Array.from(r.value), ...Array.from(r.variance)]);
}

/**
 * Samples of a real signal from a half spectrum.
 * @customfunction IRFFT
 * @param x Range of the half spectrum, row by row as re hi, re lo, im hi, im lo.
 * @param n Number of real samples to give, a whole number from 0 to 2^32.
 * @returns A column of hi, lo pairs of the samples.
 */
export function irfft(x: number[][], n: number): number[][] {
  return call(() => column(engine().f64.irfft(flat(x), wholeInt(n, "n"))));
}

/**
 * Fourier transform of complex samples with the uncertainty of each output.
 * @customfunction FFT_U
 * @param x Range of samples, row by row as re hi, re lo, im hi, im lo.
 * @param direction -1 for the forward transform, 1 for the inverse sign.
 * @param stdDev Range of standard deviations as re, im pairs, one per sample or one in all.
 * @returns A column: the values of the spectrum, then the variances re, im, cov of each output.
 */
export function fftU(x: number[][], direction: number, stdDev: number[][]): number[][] {
  return call(() => {
    if (direction !== -1 && direction !== 1) {
      throw excelError("#NUM!", "invalid input direction: -1 or 1 needed");
    }
    return withVariance(engine().f64.fft(flat(x), direction, { stdDev: flat(stdDev) }));
  });
}

/**
 * Fourier transform of real samples with the uncertainty of each output.
 * @customfunction RFFT_U
 * @param x Range of real samples, row by row as hi, lo pairs.
 * @param stdDev Range of standard deviations, one per sample or one in all.
 * @returns A column: the values of the half spectrum, then the variances re, im, cov of each output.
 */
export function rfftU(x: number[][], stdDev: number[][]): number[][] {
  return call(() => withVariance(engine().f64.rfft(flat(x), { stdDev: flat(stdDev) })));
}

/**
 * Length of the scratch space that a convolution needs.
 * @customfunction CONVOLVE_SCRATCH_LEN
 * @param n Number of samples of the first list, a whole number from 0 to 2^32.
 * @param m Number of samples of the second list, a whole number from 0 to 2^32.
 * @returns Number of doubles.
 */
export function convolveScratchLen(n: number, m: number): number {
  return call(() => engine().f64.convolveScratchLen(wholeInt(n, "n"), wholeInt(m, "m")));
}

/**
 * Length of the scratch space that a chirp z-transform needs.
 * @customfunction CZT_SCRATCH_LEN
 * @param n Number of input samples, a whole number from 0 to 2^32.
 * @param count Number of output points, a whole number from 0 to 2^32.
 * @returns Number of doubles.
 */
export function cztScratchLen(n: number, count: number): number {
  return call(() => engine().f64.cztScratchLen(wholeInt(n, "n"), wholeInt(count, "count")));
}

/**
 * Linear convolution of two real lists.
 * @customfunction CONVOLVE
 * @param a Range of the first list, row by row as hi, lo pairs.
 * @param b Range of the second list, row by row as hi, lo pairs.
 * @returns A column of hi, lo pairs of the result.
 */
export function convolve(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.convolve(flat(a), flat(b))));
}

/**
 * Linear convolution of two real lists with the uncertainty of each output.
 * @customfunction CONVOLVE_U
 * @param a Range of the first list, row by row as hi, lo pairs.
 * @param b Range of the second list, row by row as hi, lo pairs.
 * @param stdDevA Range of standard deviations of a, one per sample or one in all.
 * @param stdDevB Range of standard deviations of b, one per sample or one in all.
 * @returns A column: the hi, lo pairs of the result, then the variance of each output.
 */
export function convolveU(
  a: number[][],
  b: number[][],
  stdDevA: number[][],
  stdDevB: number[][],
): number[][] {
  return call(() =>
    withVariance(
      engine().f64.convolve(flat(a), flat(b), { stdDevA: flat(stdDevA), stdDevB: flat(stdDevB) }),
    ),
  );
}

/**
 * Chirp z-transform of complex samples.
 * @customfunction CZT
 * @param x Range of samples, row by row as re hi, re lo, im hi, im lo.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param count Number of output points, a whole number from 0 to 2^32.
 * @returns A column of re hi, re lo, im hi, im lo of the points.
 */
export function czt(x: number[][], start: number, step: number, count: number): number[][] {
  return call(() => column(engine().f64.czt(flat(x), start, step, wholeInt(count, "count"))));
}

/**
 * Chirp z-transform of complex samples with the uncertainty of each output.
 * @customfunction CZT_U
 * @param x Range of samples, row by row as re hi, re lo, im hi, im lo.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param count Number of output points, a whole number from 0 to 2^32.
 * @param stdDev Range of standard deviations as re, im pairs, one per sample or one in all.
 * @returns A column: the values of the points, then the variances re, im, cov of each output.
 */
export function cztU(
  x: number[][],
  start: number,
  step: number,
  count: number,
  stdDev: number[][],
): number[][] {
  return call(() =>
    withVariance(
      engine().f64.czt(flat(x), start, step, wholeInt(count, "count"), { stdDev: flat(stdDev) }),
    ),
  );
}

/**
 * Length of the scratch space that a deconvolution needs.
 * @customfunction DECONVOLVE_SCRATCH_LEN
 * @param n Number of samples, a whole number from 0 to 2^32.
 * @returns Number of doubles.
 */
export function deconvolveScratchLen(n: number): number {
  return call(() => engine().f64.deconvolveScratchLen(wholeInt(n, "n")));
}

/**
 * Circular deconvolution of a list by a kernel.
 * @customfunction DECONVOLVE
 * @param y Range of the measured list, row by row as hi, lo pairs.
 * @param h Range of the kernel, row by row as hi, lo pairs.
 * @returns A column: the hi, lo pairs of the result, then the factor (largest over smallest magnitude).
 */
export function deconvolve(y: number[][], h: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.deconvolve(flat(y), flat(h));
    return column([...Array.from(r.value), r.factor]);
  });
}

/**
 * Circular deconvolution with the uncertainty of each output.
 * @customfunction DECONVOLVE_U
 * @param y Range of the measured list, row by row as hi, lo pairs.
 * @param h Range of the kernel, row by row as hi, lo pairs.
 * @param stdDev Range of standard deviations of y, one per sample or one in all.
 * @returns A column: the hi, lo pairs of the result, the variance of each output, then the factor.
 */
export function deconvolveU(y: number[][], h: number[][], stdDev: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.deconvolve(flat(y), flat(h), { stdDev: flat(stdDev) });
    return column([...Array.from(r.value), ...Array.from(r.variance ?? []), r.factor]);
  });
}

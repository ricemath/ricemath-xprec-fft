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

import type { NumberForms } from './number_forms.js';
export type { NumberForms, Ratio } from './number_forms.js';

/** The kind of an error. */
export type ErrorKind = 'invalid_input' | 'length' | 'overflow' | 'internal';

/** A list of numbers: `number[]` or a typed array. */
export type Numbers = ArrayLike<number>;

/** The error of every function. `argument` is the Rust argument name, for example `std_dev`. */
export class XprecFftError extends Error {
  constructor(kind: ErrorKind, argument: string, reason: string);
  readonly kind: ErrorKind;
  readonly argument: string;
  readonly reason: string;
}

/** Options of a transform of complex samples: `stdDev` has `[re, im]` pairs, one per sample or one in all. */
export interface ComplexOptions {
  stdDev?: Numbers;
}
/** Options of a transform of real samples: `stdDev` has one value per sample, or one in all. */
export interface RealOptions {
  stdDev?: Numbers;
}
/** Options of `convolve`. Each list has one value per sample, or one in all. */
export interface ConvolveOptions {
  stdDevA?: Numbers;
  stdDevB?: Numbers;
}

/** A complex result with the variances `[re, im, cov]` of each output. */
export interface WithComplexVariance {
  value: Float64Array;
  variance: Float64Array;
}
/** A real result with the variance of each output. */
export interface WithVariance {
  value: Float64Array;
  variance: Float64Array;
}
/** The result of `deconvolve`. */
export interface Deconvolved {
  value: Float64Array;
  /** The largest over the smallest spectral magnitude of the kernel. */
  factor: number;
  variance?: Float64Array;
}

/** The standard uncertainties of the amplitude and the phase (radians). */
export interface PolarUncertainty {
  amplitude: number;
  phase: number;
}

/** The functions of one wasm instance. */
export interface XprecFft extends NumberForms {
  ddNew(hi: number, lo: number): number[];
  ddFrom(value: number): number[];
  ddHi(value: Numbers): number;
  ddLo(value: Numbers): number;
  ddIsFinite(value: Numbers): boolean;
  ddAdd(a: Numbers, b: Numbers): number[];
  ddSub(a: Numbers, b: Numbers): number[];
  ddMul(a: Numbers, b: Numbers): number[];
  ddDiv(a: Numbers, b: Numbers): number[];
  ddNeg(a: Numbers): number[];
  ddSqrt(a: Numbers): number[];
  /** Cosine and sine of 2 pi k / n as `[reHi, reLo, imHi, imLo]`. */
  unit(k: bigint, n: bigint): number[];
  fftScratchLen(n: number): number;
  convolveScratchLen(n: number, m: number): number;
  cztScratchLen(n: number, count: number): number;
  deconvolveScratchLen(n: number): number;
  fft(x: Numbers, direction: -1 | 1): Float64Array;
  fft(x: Numbers, direction: -1 | 1, options: ComplexOptions & { stdDev: Numbers }): WithComplexVariance;
  fft(x: Numbers, direction: -1 | 1, options?: ComplexOptions): Float64Array | WithComplexVariance;
  rfft(x: Numbers): Float64Array;
  rfft(x: Numbers, options: RealOptions & { stdDev: Numbers }): WithComplexVariance;
  rfft(x: Numbers, options?: RealOptions): Float64Array | WithComplexVariance;
  irfft(x: Numbers, n: number): Float64Array;
  convolve(a: Numbers, b: Numbers): Float64Array;
  convolve(a: Numbers, b: Numbers, options: ConvolveOptions): WithVariance;
  czt(x: Numbers, start: number, step: number, count: number): Float64Array;
  czt(x: Numbers, start: number, step: number, count: number, options: ComplexOptions & { stdDev: Numbers }): WithComplexVariance;
  czt(x: Numbers, start: number, step: number, count: number, options?: ComplexOptions): Float64Array | WithComplexVariance;
  deconvolve(y: Numbers, h: Numbers, options?: RealOptions): Deconvolved;
  amplitudePhaseUncertainty(value: Numbers, variance: Numbers): PolarUncertainty;
}

/** Starts the package from the wasm file as bytes, a compiled module or a fetch response. */
export function init(source: BufferSource | WebAssembly.Module | Response | Promise<Response>): Promise<XprecFft>;
export default init;

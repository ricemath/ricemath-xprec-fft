/**
 * @ricemath/xprec-fft: Fourier transform, convolution, chirp z-transform and deconvolution
 * with about 32 decimal digits, in pairs of f64 numbers. The module has no dependency.
 *
 * A double-double value is a pair `[hi, lo]`. A sequence is a flat array of pairs. A complex
 * sequence is a flat array of `[reHi, reLo, imHi, imLo]` groups.
 */

/** @typedef {'invalid_input' | 'length' | 'overflow' | 'internal'} ErrorKind */

/**
 * @typedef {object} Exports
 * @property {WebAssembly.Memory} memory
 * @property {(len: number) => number} rm_arena
 * @property {(op: number, desc: number) => number} rm_call
 * @property {() => number} rm_err_name_ptr
 * @property {() => number} rm_err_name_len
 * @property {() => number} rm_err_reason_ptr
 * @property {() => number} rm_err_reason_len
 */

import { numberForms } from './number_forms.js';

const KINDS = /** @type {const} */ ({ 1: 'invalid_input', 2: 'length', 3: 'overflow' });

/** The error of every function: the kind, the name of the argument and the reason. */
export class XprecFftError extends Error {
  /**
   * @param {ErrorKind} kind
   * @param {string} argument
   * @param {string} reason
   */
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = 'XprecFftError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/**
 * @param {string} argument
 * @param {string} reason
 * @returns {XprecFftError}
 */
function invalid(argument, reason) {
  return new XprecFftError('invalid_input', argument, reason);
}

/**
 * A flat list of numbers whose length is a multiple of `per`.
 * @param {ArrayLike<number>} values
 * @param {number} per
 * @param {string} name
 * @returns {Float64Array}
 */
function flat(values, per, name) {
  if (values === null || typeof values !== 'object' || typeof values.length !== 'number') {
    throw invalid(name, 'must be an array of numbers');
  }
  if (values.length % per !== 0) {
    throw invalid(name, `length must be a multiple of ${per}`);
  }
  return Float64Array.from(values);
}

/**
 * @param {number} n
 * @param {string} name
 * @returns {bigint}
 */
function count(n, name) {
  if (!Number.isSafeInteger(n) || n < 0 || n > 0xffffffff) {
    throw invalid(name, 'must be an integer from 0 to 2^32 - 1');
  }
  return BigInt(n);
}

/** One call: the descriptor (slots 0 to 15) and the regions after it. */
class Plan {
  constructor() {
    this.size = 16;
    /** @type {Array<[number, Float64Array]>} */
    this.parts = [];
    /** @type {Array<number | bigint>} */
    this.desc = [];
  }

  /**
   * Adds an input region and its offset slot.
   * @param {Float64Array} values
   * @returns {number}
   */
  put(values) {
    const off = this.size;
    this.parts.push([off, values]);
    this.size += values.length;
    return off;
  }

  /**
   * Adds an output region.
   * @param {number} len
   * @returns {number}
   */
  reserve(len) {
    const off = this.size;
    this.size += len;
    return off;
  }
}

/**
 * Runs one operation. Returns the output regions as copies. The arena is freed in every case.
 * @param {Exports} ex
 * @param {number} op
 * @param {Plan} plan
 * @param {Array<[number, number]>} outputs  Pairs of offset and length of the results to read.
 * @returns {Float64Array[]}
 */
function exec(ex, op, plan, outputs) {
  try {
    const ptr = ex.rm_arena(plan.size);
    if (ptr === 0) {
      throw new XprecFftError('internal', 'memory', 'no memory');
    }
    const f = new Float64Array(ex.memory.buffer, ptr, plan.size);
    const u = new BigUint64Array(ex.memory.buffer, ptr, plan.size);
    plan.desc.forEach((v, i) => {
      if (typeof v === 'bigint') {
        u[i] = v;
      } else {
        f[i] = v;
      }
    });
    for (const [off, values] of plan.parts) {
      f.set(values, off);
    }
    const rc = ex.rm_call(op, 0);
    if (rc !== 0) {
      throw readError(ex, rc);
    }
    const after = new Float64Array(ex.memory.buffer, ptr, plan.size);
    return outputs.map(([off, len]) => after.slice(off, off + len));
  } finally {
    ex.rm_arena(0);
  }
}

/**
 * @param {Exports} ex
 * @param {number} rc
 * @returns {XprecFftError}
 */
function readError(ex, rc) {
  const dec = new TextDecoder();
  const text = (/** @type {number} */ p, /** @type {number} */ n) =>
    dec.decode(new Uint8Array(ex.memory.buffer, p, n));
  const kind = rc === 1 || rc === 2 || rc === 3 ? KINDS[rc] : 'internal';
  const name = text(ex.rm_err_name_ptr(), ex.rm_err_name_len());
  const reason = text(ex.rm_err_reason_ptr(), ex.rm_err_reason_len());
  return new XprecFftError(kind, name, reason);
}

/**
 * Standard uncertainties of a complex sequence as pairs.
 * @param {ArrayLike<number>} std
 * @returns {Float64Array}
 */
function pairsOf(std) {
  return flat(std, 2, 'std_dev');
}

/**
 * Real standard uncertainties as `[s, 0]` pairs.
 * @param {ArrayLike<number>} std
 * @returns {Float64Array}
 */
function realPairs(std) {
  const s = flat(std, 1, 'std_dev');
  const out = new Float64Array(s.length * 2);
  s.forEach((v, i) => {
    out[2 * i] = v;
  });
  return out;
}

/**
 * Builds the API of one wasm instance.
 * @param {Exports} ex
 */
function build(ex) {
  /**
   * @param {number} op
   * @param {Array<number | bigint>} desc
   * @param {number} outLen
   * @param {number} slot  The descriptor slot for the output offset.
   */
  const scalar = (op, desc, outLen, slot) => {
    const plan = new Plan();
    plan.desc = desc;
    plan.desc[slot] = BigInt(plan.reserve(outLen));
    return exec(ex, op, plan, [[Number(plan.desc[slot]), outLen]])[0] ?? new Float64Array(0);
  };
  /**
   * @param {number} op
   * @param {ArrayLike<number>} a
   * @param {ArrayLike<number>} b
   * @returns {number[]}
   */
  const binary = (op, a, b) => {
    const x = flat(a, 2, 'a');
    const y = flat(b, 2, 'b');
    const out = scalar(op, [x[0] ?? 0, x[1] ?? 0, y[0] ?? 0, y[1] ?? 0, 0n, 1n], 2, 4);
    return Array.from(out);
  };
  /**
   * @param {number} op
   * @param {ArrayLike<number>} a
   * @returns {number[]}
   */
  const unary = (op, a) => binary(op, a, [0, 0]);
  /**
   * @param {number} op
   * @param {number} n
   * @param {number} m
   * @returns {number}
   */
  const scratch = (op, n, m) =>
    scalar(op, [count(n, 'n'), count(m, 'm'), 0n], 1, 2)[0] ?? 0;

  /**
   * @param {Plan} plan
   * @param {number} slot
   * @param {Float64Array} values
   * @param {number} per
   */
  const input = (plan, slot, values, per) => {
    plan.desc[slot] = BigInt(plan.put(values));
    plan.desc[slot + 1] = BigInt(values.length / per);
  };
  /**
   * @param {Plan} plan
   * @param {number} slot
   * @param {number} n
   * @param {number} per
   * @returns {[number, number]}
   */
  const output = (plan, slot, n, per) => {
    const off = plan.reserve(n * per);
    plan.desc[slot] = BigInt(off);
    plan.desc[slot + 1] = BigInt(n);
    return [off, n * per];
  };
  /** @param {Float64Array} v */
  const lenOf = (v) => v.length;

  /**
   * Transform with a complex or real input and a complex output of `n` items.
   * @param {number} op
   * @param {number} opU
   * @param {Float64Array} x
   * @param {number} per
   * @param {Array<number | bigint | undefined>} extra  Slots after the input pair.
   * @param {number} n
   * @param {Float64Array | undefined} std
   */
  const spectrum = (op, opU, x, per, extra, n, std) => {
    const plan = new Plan();
    input(plan, 0, x, per);
    let slot = 2;
    for (const e of extra) {
      plan.desc[slot] = /** @type {number | bigint} */ (e);
      slot += 1;
    }
    if (std === undefined) {
      const out = output(plan, slot, n, 4);
      const [value] = exec(ex, op, plan, [out]);
      return { value: value ?? new Float64Array(0) };
    }
    input(plan, slot, std, 2);
    const out = output(plan, slot + 2, n, 4);
    const variance = output(plan, slot + 4, n, 3);
    const [value, v] = exec(ex, opU, plan, [out, variance]);
    return { value: value ?? new Float64Array(0), variance: v ?? new Float64Array(0) };
  };
  /** @param {{stdDev?: ArrayLike<number>} | undefined} o */
  const optStd = (o) => (o?.stdDev === undefined ? undefined : o.stdDev);
  /**
   * @param {{value: Float64Array, variance?: Float64Array}} r
   * @param {boolean} withStd
   */
  const shape = (r, withStd) => (withStd ? r : r.value);

  const api = {
    ddNew: (/** @type {number} */ hi, /** @type {number} */ lo) => unary(20, [hi, lo]),
    ddFrom: (/** @type {number} */ v) => unary(21, [v, 0]),
    ddHi: (/** @type {ArrayLike<number>} */ v) => flat(v, 2, 'value')[0] ?? 0,
    ddLo: (/** @type {ArrayLike<number>} */ v) => flat(v, 2, 'value')[1] ?? 0,
    ddIsFinite: (/** @type {ArrayLike<number>} */ v) => {
      const x = flat(v, 2, 'value');
      return scalar(28, [x[0] ?? 0, x[1] ?? 0, 0, 0, 0n], 1, 4)[0] === 1;
    },
    ddAdd: (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) =>
      binary(22, a, b),
    ddSub: (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) =>
      binary(23, a, b),
    ddMul: (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) =>
      binary(24, a, b),
    ddDiv: (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) =>
      binary(25, a, b),
    ddNeg: (/** @type {ArrayLike<number>} */ a) => unary(26, a),
    ddSqrt: (/** @type {ArrayLike<number>} */ a) => unary(27, a),
    /**
     * @param {bigint} k
     * @param {bigint} n
     */
    unit: (k, n) => {
      const big = (/** @type {bigint} */ v, /** @type {string} */ name) => {
        if (typeof v !== 'bigint' || v < 0n || v >= 1n << 64n) {
          throw invalid(name, 'must be a bigint from 0 to 2^64 - 1');
        }
        return v;
      };
      const out = scalar(34, [big(k, 'k'), big(n, 'n'), 0n, 1n], 4, 2);
      return Array.from(out);
    },
    fftScratchLen: (/** @type {number} */ n) => scratch(30, n, 0),
    convolveScratchLen: (/** @type {number} */ n, /** @type {number} */ m) => scratch(31, n, m),
    cztScratchLen: (/** @type {number} */ n, /** @type {number} */ c) => scratch(32, n, c),
    deconvolveScratchLen: (/** @type {number} */ n) => scratch(33, n, 0),
    /**
     * @param {ArrayLike<number>} x
     * @param {-1 | 1} direction
     * @param {{stdDev?: ArrayLike<number>}} [options]
     */
    fft: (x, direction, options) => {
      const xs = flat(x, 4, 'x');
      if (direction !== -1 && direction !== 1) {
        throw invalid('direction', 'must be -1 or +1');
      }
      const std = optStd(options);
      const dir = direction === -1 ? 0n : 1n;
      const r = spectrum(1, 7, xs, 4, [dir], lenOf(xs) / 4, std === undefined ? undefined : pairsOf(std));
      return shape(r, std !== undefined);
    },
    /**
     * @param {ArrayLike<number>} x
     * @param {{stdDev?: ArrayLike<number>}} [options]
     */
    rfft: (x, options) => {
      const xs = flat(x, 2, 'x');
      const std = optStd(options);
      const n = Math.floor(lenOf(xs) / 4) + 1;
      const r = spectrum(2, 8, xs, 2, [], n, std === undefined ? undefined : realPairs(std));
      return shape(r, std !== undefined);
    },
    /**
     * @param {ArrayLike<number>} x
     * @param {number} n
     */
    irfft: (x, n) => {
      const xs = flat(x, 4, 'x');
      const plan = new Plan();
      input(plan, 0, xs, 4);
      const out = output(plan, 2, Number(count(n, 'n')), 2);
      return exec(ex, 3, plan, [out])[0] ?? new Float64Array(0);
    },
    /**
     * @param {ArrayLike<number>} a
     * @param {ArrayLike<number>} b
     * @param {{stdDevA?: ArrayLike<number>, stdDevB?: ArrayLike<number>}} [options]
     */
    convolve: (a, b, options) => {
      const as = flat(a, 2, 'a');
      const bs = flat(b, 2, 'b');
      const plan = new Plan();
      input(plan, 0, as, 2);
      input(plan, 2, bs, 2);
      const total = Math.max(as.length / 2 + bs.length / 2 - 1, 0);
      const withStd = options?.stdDevA !== undefined || options?.stdDevB !== undefined;
      if (!withStd) {
        const out = output(plan, 4, total, 2);
        return exec(ex, 4, plan, [out])[0] ?? new Float64Array(0);
      }
      const zero = [0];
      input(plan, 4, flat(options?.stdDevA ?? zero, 1, 'std_dev_a'), 1);
      input(plan, 6, flat(options?.stdDevB ?? zero, 1, 'std_dev_b'), 1);
      const out = output(plan, 8, total, 2);
      const variance = output(plan, 10, total, 1);
      const [value, v] = exec(ex, 9, plan, [out, variance]);
      return { value: value ?? new Float64Array(0), variance: v ?? new Float64Array(0) };
    },
    /**
     * @param {ArrayLike<number>} x
     * @param {number} start
     * @param {number} step
     * @param {number} outCount
     * @param {{stdDev?: ArrayLike<number>}} [options]
     */
    czt: (x, start, step, outCount, options) => {
      const xs = flat(x, 4, 'x');
      const std = optStd(options);
      const n = Number(count(outCount, 'count'));
      const r = spectrum(5, 10, xs, 4, [Number(start), Number(step)], n, std === undefined ? undefined : pairsOf(std));
      return shape(r, std !== undefined);
    },
    /**
     * @param {ArrayLike<number>} y
     * @param {ArrayLike<number>} h
     * @param {{stdDev?: ArrayLike<number>}} [options]
     */
    deconvolve: (y, h, options) => {
      const ys = flat(y, 2, 'y');
      const hs = flat(h, 2, 'h');
      const plan = new Plan();
      input(plan, 0, ys, 2);
      input(plan, 2, hs, 2);
      const n = ys.length / 2;
      const std = optStd(options);
      if (std === undefined) {
        const out = output(plan, 4, n, 2);
        plan.desc[6] = BigInt(plan.reserve(1));
        const [value, factor] = exec(ex, 6, plan, [out, [Number(plan.desc[6]), 1]]);
        return { value: value ?? new Float64Array(0), factor: factor?.[0] ?? Number.NaN };
      }
      input(plan, 4, flat(std, 1, 'std_dev'), 1);
      const out = output(plan, 6, n, 2);
      const variance = output(plan, 8, n, 1);
      plan.desc[10] = BigInt(plan.reserve(1));
      const [value, v, factor] = exec(ex, 11, plan, [out, variance, [Number(plan.desc[10]), 1]]);
      return {
        value: value ?? new Float64Array(0),
        variance: v ?? new Float64Array(0),
        factor: factor?.[0] ?? Number.NaN,
      };
    },
    /**
     * @param {ArrayLike<number>} value  `[reHi, reLo, imHi, imLo]`
     * @param {ArrayLike<number>} variance  `[re, im, cov]`
     */
    amplitudePhaseUncertainty: (value, variance) => {
      const v = flat(value, 4, 'value');
      const w = flat(variance, 3, 'variance');
      if (v.length !== 4 || w.length !== 3) {
        throw invalid(v.length !== 4 ? 'value' : 'variance', 'wrong length');
      }
      const desc = [v[0] ?? 0, v[1] ?? 0, v[2] ?? 0, v[3] ?? 0, w[0] ?? 0, w[1] ?? 0, w[2] ?? 0, 0n, 2n];
      const out = scalar(40, desc, 2, 7);
      return { amplitude: out[0] ?? Number.NaN, phase: out[1] ?? Number.NaN };
    },
  };
  const fail = (/** @type {ErrorKind} */ kind, /** @type {string} */ name, /** @type {string} */ reason) =>
    new XprecFftError(kind, name, reason);
  return { ...api, ...numberForms(api, fail) };
}

/**
 * Starts the package.
 * @param {BufferSource | WebAssembly.Module | Response | Promise<Response>} source
 *   The wasm file as bytes, a compiled module, or a fetch response.
 */
export async function init(source) {
  /** @type {WebAssembly.Instance} */
  let instance;
  if (source instanceof WebAssembly.Module) {
    instance = await WebAssembly.instantiate(source, {});
  } else if (source instanceof Response || source instanceof Promise) {
    instance = (await WebAssembly.instantiateStreaming(source, {})).instance;
  } else {
    instance = (await WebAssembly.instantiate(source, {})).instance;
  }
  return build(/** @type {Exports} */ (/** @type {unknown} */ (instance.exports)));
}

export default init;

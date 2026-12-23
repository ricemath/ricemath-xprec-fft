import { init } from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as fn from "./functions.ts";

// The few parts of Office.js that this page uses. There is no typings package.
declare const Office: { onReady(callback: () => void): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

type CustomFunction = (...args: never[]) => unknown;

/** Every function id of `functions.json` and the function that it calls. */
export const functionMap: Readonly<Record<string, CustomFunction>> = {
  UNIT: fn.unit,
  FFT_SCRATCH_LEN: fn.fftScratchLen,
  FFT: fn.fft,
  RFFT: fn.rfft,
  IRFFT: fn.irfft,
  FFT_U: fn.fftU,
  RFFT_U: fn.rfftU,
  CONVOLVE_SCRATCH_LEN: fn.convolveScratchLen,
  CZT_SCRATCH_LEN: fn.cztScratchLen,
  CONVOLVE: fn.convolve,
  CONVOLVE_U: fn.convolveU,
  CZT: fn.czt,
  CZT_U: fn.cztU,
  DECONVOLVE_SCRATCH_LEN: fn.deconvolveScratchLen,
  DECONVOLVE: fn.deconvolve,
  DECONVOLVE_U: fn.deconvolveU,
};

/** Loads the module next to the page, sets the engine and the error factory, and associates the ids. */
async function start(): Promise<void> {
  const module = new URL("ricemath_xprec_fft_wasm.wasm", document.baseURI);
  setEngine({ f64: await init(fetch(module)) });
  const codes: Record<ExcelErrorCode, string> = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, f] of Object.entries(functionMap)) {
    CustomFunctions.associate(id, f);
  }
}

if (typeof Office !== "undefined") {
  Office.onReady(() => {
    void start();
  });
}

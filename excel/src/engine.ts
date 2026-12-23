import { XprecFftError } from "../../wasm/js/index.js";
import type { XprecFft } from "../../wasm/js/index.js";

/** The loaded engine. `f64` holds the double-precision functions of the wrapper. */
export interface Engine {
  readonly f64: XprecFft;
}

/** The Excel error codes. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

let current: Engine | undefined;
let errorFactory: (code: ExcelErrorCode, message: string) => Error = (code, message) =>
  new Error(code + " " + message);

/** Sets the loaded engine. */
export function setEngine(e: Engine): void {
  current = e;
}

/** Gives the loaded engine; throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) {
    throw new Error("engine is not loaded: call setEngine first");
  }
  return current;
}

/** Sets the function that makes an Excel error (part 3 passes `CustomFunctions.Error`). */
export function setErrorFactory(f: (code: ExcelErrorCode, message: string) => Error): void {
  errorFactory = f;
}

/** Makes an Excel error with the factory. */
export function excelError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

/** Runs `fn` and maps an `XprecFftError` to an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (e) {
    if (e instanceof XprecFftError) {
      const text = e.argument + ": " + e.reason;
      if (e.kind === "invalid_input") {
        throw excelError("#NUM!", "invalid input " + text);
      }
      throw excelError("#VALUE!", e.kind + " " + text);
    }
    throw e;
  }
}

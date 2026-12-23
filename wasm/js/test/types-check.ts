// Compiled by the gate: the declared types accept the documented calls and reject a wrong one.
import { init, XprecFftError, type XprecFft } from '../index.js';

export async function check(bytes: Uint8Array): Promise<void> {
  const api: XprecFft = await init(bytes);
  const plain: Float64Array = api.fft(new Float64Array(4), -1);
  const withStd = api.fft([1, 0, 0, 0], 1, { stdDev: [0.5, 0.5] });
  const v: Float64Array = withStd.variance;
  const r = api.deconvolve([1, 0], [1, 0]);
  const factor: number = r.factor;
  const k: number[] = api.unit(1n, 4n);
  // @ts-expect-error a direction other than -1 or +1 is a type error
  api.fft([1, 0, 0, 0], 0);
  try {
    api.fft([], -1);
  } catch (e) {
    if (e instanceof XprecFftError) {
      const text: string = `${e.kind} ${e.argument} ${e.reason}`;
      void text;
    }
  }
  void [plain, v, factor, k];
}

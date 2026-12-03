import { readFileSync } from 'node:fs';
import { HtHxError, load } from './ht-hx.js';

const m = await load(readFileSync(process.argv[2]));
console.log(`counterflow effectiveness: ${m.f64.counterflowEffectiveness(2, 0.5)}`);
console.log(`shell tube effectiveness f32: ${m.f32.shellTubeEffectiveness(2, 0.5, 2)}`);
console.log(`crossflow unmixed effectiveness: ${m.f64.crossflowUnmixedEffectiveness(2, 0.5)}`);
console.log(`counterflow LMTD: ${m.f64.counterflowLmtd(100, 80, 20, 40)}`);
const rating = m.f64.rate(0, 1, 100, 20, 2, 3, 2);
console.log(`rating: ${rating.duty} ${rating.t_hot_out} ${rating.t_cold_out}`);
try {
  m.f64.counterflowEffectiveness(-1, 0.5);
} catch (e) {
  if (!(e instanceof HtHxError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}

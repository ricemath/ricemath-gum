// Example for docs/wasm.md: node wasm/js/example.mjs <path to ricemath_gum_wasm.wasm>
import { readFileSync } from 'node:fs';
import { load, GumError } from './gum.js';

const m = await load(readFileSync(process.argv[2]));
const f = m.f64;
console.log(`version ${m.version}`);
console.log(`normalCdf(0) = ${f.normalCdf(0)}`);
console.log(`studentTQuantile(0.975, 10) = ${f.studentTQuantile(0.975, 10)}`);
console.log(`combinedStandardUncertainty([3, 4], [1, 1]) = ${f.combinedStandardUncertainty([3, 4], [1, 1])}`);
console.log(`typeBRectangular(1) = ${f.typeBRectangular(1)}`);
const a = f.typeAEvaluation([1, 2, 3, 4, 5]);
console.log(`typeAEvaluation([1, 2, 3, 4, 5]) = ${JSON.stringify(a)}`);
try {
  f.normalQuantile(-1);
} catch (error) {
  if (!(error instanceof GumError)) throw error;
  console.log(`error: status ${error.status}, code ${error.code}, input ${error.input}, reason ${error.reason}`);
}

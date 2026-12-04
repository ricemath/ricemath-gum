import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const cells: [string, () => number | number[][]][] = [
  ["=GUM.NORMAL_CDF(1)", (): number => f.normal_cdf(1)],
  ["=GUM.STUDENT_T_QUANTILE(0.975,10)", (): number => f.student_t_quantile(0.975, 10)],
  [
    "=GUM.COMBINED_STANDARD_UNCERTAINTY({3,4},{1,1})",
    (): number => f.combined_standard_uncertainty([[3, 4]], [[1, 1]]),
  ],
  ["=GUM.TYPE_B_RECTANGULAR(1)", (): number => f.type_b_rectangular(1)],
  ["=GUM.COVERAGE_FACTOR(0.95,10)", (): number => f.coverage_factor(0.95, 10)],
  ["=GUM.NORMAL_QUANTILE(-1)", (): number => f.normal_quantile(-1)],
  [
    '=GUM.MONTE_CARLO_ADAPTIVE(0,{0,0,1,0},"1",0.95,15,20000)',
    (): number[][] => f.monte_carlo_adaptive(0, [[0, 0, 1, 0]], "1", 0.95, 15, 20000),
  ],
];
console.log("Formula | Cell value / hover message");
for (const [formula, evaluate] of cells) {
  try {
    const value = evaluate();
    if (typeof value !== "number") throw new Error("Expected an error cell");
    console.log(`${formula} | ${value.toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

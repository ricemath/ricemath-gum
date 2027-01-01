import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results, words } from "./lib/fixtures.ts";
type Argument = number | string | number[][];
// n: scalar, b: exact u64 bits, l: length-prefixed range, d: distribution range, r: remaining range.
const layouts: Record<string, [string, string]> = {
  uniform_open: ["b", "0"],
  sample: ["nnnnb", "01234"],
  combined_standard_uncertainty: ["lr", "01"],
  combined_standard_uncertainty_covariance: ["lr", "01"],
  combined_standard_uncertainty_correlated: ["llr", "012"],
  effective_degrees_of_freedom: ["llr", "012"],
  relative_uncertainty_power_model: ["llr", "012"],
  type_a_covariance_of_means: ["lr", "01"],
  type_a_correlation: ["lr", "01"],
  uncertainty_contributions: ["lr", "01"],
  contribution_shares: ["lr", "01"],
  output_covariance: ["nlr", "102"],
  output_correlation: ["nr", "10"],
  sensitivity_coefficients: ["nr", "01"],
  mixed_derivatives: ["nnnr", "0312"],
  second_order_standard_uncertainty: ["nlr", "012"],
  type_a_evaluation: ["r", "0"],
  mc_summary: ["nr", "10"],
  mc_multivariate_summary: ["nr", "10"],
  mc_coverage_region_factor: ["nnllr", "40231"],
  monte_carlo_fixed: ["nnbnd", "04213"],
  monte_carlo_adaptive: ["nnbnnd", "052143"],
  monte_carlo_fixed_correlated: ["nnbnlr", "045213"],
  uncertainty_budget: ["nnlllr", "023451"],
};
function argumentsFor(name: string, raw: string[]): Argument[] {
  const layout = layouts[name];
  if (!layout) return raw.map(number);
  const args: Argument[] = [];
  let i = 0;
  for (const token of layout[0]) {
    const word = raw[i];
    if (token === "n" || token === "b") {
      assert.ok(word);
      args.push(token === "b" ? BigInt(`0x${word}`).toString() : number(word));
      i++;
    } else {
      const length = token === "r" ? raw.length - i : number(word ?? "0") * (token === "d" ? 4 : 1);
      if (token !== "r") i++;
      args.push([raw.slice(i, i + length).map(number)]);
      i += length;
    }
  }
  return Array.from(layout[1], (index): Argument => {
    const arg = args[Number(index)];
    assert.ok(arg !== undefined);
    return arg;
  });
}
await test("part 2 exposes every required custom function", (): void => {
  for (const name of (
    "output_correlation sensitivity_coefficients mixed_derivatives normal_cdf normal_quantile " +
    "uniform_open sample second_order_standard_uncertainty student_t_cdf student_t_quantile " +
    "coverage_factor_trapezoidal coverage_probability_trapezoidal coverage_factor_arcsine " +
    "coverage_factor expanded_uncertainty coverage_probability coverage_region_probability " +
    "coverage_region_factor type_a_evaluation type_a_covariance_of_means"
  ).split(" "))
    assert.equal(typeof Reflect.get(functions, name), "function", name);
});
const rows = await results();
const wasm = process.env.RICEMATH_GUM_WASM;
assert.ok(wasm, "RICEMATH_GUM_WASM must name the wasm module");
const gum = await load(await readFile(wasm));
setEngine(gum);
type Result = number | (number | boolean)[][];
const bound: Record<string, (...args: never[]) => Result> = functions;
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
// A number form of the wasm module (`nameF32`, `nameRatio`) has no worksheet function: a cell holds one
// 64-bit number, and the forms of Excel come with their own task. Each plain member still needs one.
function isForm(member: string): boolean {
  return /(F32|Ratio)$/.test(member) && member.replace(/(F32|Ratio)$/, "") in gum.f64;
}
function complete(bindings: object): void {
  for (const member of Object.keys(gum.f64).filter(
    (name): boolean => name !== "call" && !isForm(name),
  )) {
    const name = gum.functionNames.find(
      (name): boolean => name.replaceAll("_", "") === member.toLowerCase(),
    );
    assert.ok(
      name && typeof Reflect.get(bindings, name) === "function",
      `Missing custom function for ${member}`,
    );
    assert.equal(
      [...source.matchAll(new RegExp(`@customfunction ${name.toUpperCase()}\\s`, "g"))].length,
      1,
      member,
    );
  }
}
await test("every f64 wrapper member has exactly one custom function", (): void => {
  complete(bound);
});
await test("missing custom function fails and names its wrapper member", (): void => {
  const missing = { ...bound };
  Reflect.deleteProperty(missing, "mc_summary");
  assert.throws((): void => {
    complete(missing);
  }, /Missing custom function for mcSummary/);
});
await test("every f64 native fixture replays through Excel with equal bits or errors", async (t): Promise<void> => {
  const sources = new Map<string, string[][]>();
  let replayed = 0;
  for (const row of rows) {
    const [, , id, origin, input, output, status, field] = row;
    assert.ok(id && origin && input && output && status && field);
    const name = gum.functionNames[Number(id)];
    assert.ok(name);
    const [table, index] = origin.split(":");
    assert.ok(table && index);
    let source = sources.get(table);
    if (!source) {
      source = await fixtures(
        new URL(
          `../../tests/${table === "values" ? "fixtures" : "data"}/${table}.tsv`,
          import.meta.url,
        ),
      );
      const single = new URL(
        `../../tests/${table === "values" ? "fixtures" : "data"}/${table}_f32.tsv`,
        import.meta.url,
      );
      assert.ok((await fixtures(single)).length > 0);
      sources.set(table, source);
    }
    assert.ok(source[Number(index)], origin);
    const fn = bound[name];
    assert.ok(fn, `Missing custom function for ${name}`);
    const invoke = (): Result => fn(...(argumentsFor(name, words(input)) as never[]));
    if (Number(status) === 0) {
      const value = invoke();
      assert.deepEqual(
        (typeof value === "number" ? [value] : value.flat()).map((v): string =>
          bits(typeof v === "boolean" ? Number(v) : v),
        ),
        words(output),
        `${name} ${origin}`,
      );
    } else {
      const kind = Number(status) & 255;
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(kind === 1 || kind === 2 ? "#NUM!:" : "#VALUE!:") &&
          (field === "-" || error.message.includes(`${field}:`)),
        `${name} ${origin}`,
      );
    }
    replayed++;
  }
  assert.equal(replayed, rows.length);
  assert.ok(replayed > 0);
  t.diagnostic(`Replayed ${String(replayed)} f64 R lines`);
});
await test("empty native fields never parse as hexadecimal", (): void => {
  assert.deepEqual(words("-"), []);
  for (const word of ["0000000000000000", "8000000000000000", "7ff0000000000000"]) {
    assert.equal(bits(number(word)), word);
  }
});
await test("integer and u64 inputs reject invalid Excel values", (): void => {
  for (const value of [NaN, Infinity, -1, 0.5, 2 ** 32]) {
    assert.throws((): unknown => functions.mixed_derivatives(0, [[1]], value, 0), /#NUM!.*i/);
    assert.throws((): unknown => functions.sample(value, 0, 1, 0, "0"), /#NUM!.*distribution/);
    assert.throws((): unknown => functions.coverage_region_factor(0.95, value), /#NUM!.*m/);
  }
  for (const value of ["", "-1", "1.5", "0x10", "18446744073709551616"]) {
    assert.throws((): unknown => functions.uniform_open(value), /#NUM!.*bits/);
    assert.throws((): unknown => functions.sample(0, 0, 1, 0, value), /#NUM!.*rng/);
  }
});

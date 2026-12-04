import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results, words } from "./lib/fixtures.ts";
type Argument = number | string | number[][];
function argumentsFor(name: string, raw: string[]): Argument[] {
  const a = raw.map(number);
  const at = (i: number): number => {
    assert.ok(i in a);
    return Number(a[i]);
  };
  const range = (start: number, end = a.length): number[][] =>
    a.slice(start, end).map((value): number[] => [value]);
  if (name === "uniform_open") return [BigInt(`0x${raw[0] ?? "0"}`).toString()];
  if (name === "sample") return [...a.slice(0, 4), BigInt(`0x${raw[4] ?? "0"}`).toString()];
  if (
    [
      "combined_standard_uncertainty",
      "combined_standard_uncertainty_covariance",
      "type_a_covariance_of_means",
      "type_a_correlation",
      "uncertainty_contributions",
      "contribution_shares",
    ].includes(name)
  )
    return [range(1, 1 + at(0)), range(1 + at(0))];
  if (
    [
      "effective_degrees_of_freedom",
      "relative_uncertainty_power_model",
      "combined_standard_uncertainty_correlated",
    ].includes(name)
  ) {
    const end = 1 + at(0),
      last = end + 1 + at(end);
    return [range(1, end), range(end + 1, last), range(last)];
  }
  switch (name) {
    case "output_covariance":
      return [range(2, 2 + at(1)), at(0), range(2 + at(1))];
    case "output_correlation":
      return [range(1), at(0)];
    case "sensitivity_coefficients":
      return [at(0), range(1)];
    case "mixed_derivatives":
      return [at(0), range(3), at(1), at(2)];
    case "second_order_standard_uncertainty":
      return [at(0), range(2, 2 + at(1)), range(2 + at(1))];
    case "type_a_evaluation":
      return [range(0)];
    default:
      return remainingArguments(name, a, raw);
  }
}
function remainingArguments(name: string, a: number[], raw: string[]): Argument[] {
  const at = (i: number): number => Number(a[i]);
  const range = (start: number, end = a.length): number[][] => [a.slice(start, end)];
  switch (name) {
    case "mc_summary":
      return [range(1), at(0)];
    case "mc_multivariate_summary":
      return [range(1), at(0)];
    case "mc_coverage_region_factor": {
      const end = 3 + at(2),
        last = end + 1 + at(end);
      return [range(last), at(0), range(3, end), range(end + 1, last), at(1)];
    }
    case "monte_carlo_fixed":
    case "monte_carlo_adaptive":
      return [
        at(0),
        range(name === "monte_carlo_fixed" ? 5 : 6),
        BigInt(`0x${raw[2] ?? "0"}`).toString(),
        at(1),
        ...(name === "monte_carlo_adaptive" ? [at(4)] : []),
        at(3),
      ];
    case "monte_carlo_fixed_correlated":
      return [
        at(0),
        range(5, 5 + at(4)),
        range(5 + at(4)),
        BigInt(`0x${raw[2] ?? "0"}`).toString(),
        at(1),
        at(3),
      ];
    case "uncertainty_budget": {
      const end = 3 + at(2),
        next = end + 1 + at(end),
        last = next + 1 + at(next);
      return [
        at(0),
        range(3, end),
        range(end + 1, next),
        range(next + 1, last),
        range(last),
        at(1),
      ];
    }
    default:
      return a;
  }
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
function complete(bindings: object): void {
  for (const member of Object.keys(gum.f64).filter((name): boolean => name !== "call")) {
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

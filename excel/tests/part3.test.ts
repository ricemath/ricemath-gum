import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
const wasm = process.env.RICEMATH_GUM_WASM;
assert.ok(wasm);
const gum = await load(await readFile(wasm));
setEngine(gum);
const g = gum.f64;
function packed(value: unknown): unknown {
  if (typeof value === "number") return bits(value);
  if (typeof value === "boolean") return value;
  if (Array.isArray(value)) return value.flatMap((v: unknown): unknown[] => [packed(v)]).flat();
  assert.ok(value && typeof value === "object");
  return packed(Object.values(value));
}
for (const k of [1, 2]) {
  await test(`part 3 matches every wrapper member bit for bit, input ${String(k)}`, (): void => {
    const a = [
      [k, 2 * k],
      [3 * k, 4 * k],
    ];
    const c = [[1, -k]],
      u = [[0, k]],
      nu = [[Infinity, 7]];
    const d = [[0, k, 0, 0]];
    const af = a.flat(),
      cf = c.flat(),
      uf = u.flat(),
      nf = nuf,
      df = d.flat();
    const cases: [string, unknown[], unknown[]][] = [
      ["type_a_correlation", [a, a], [af, af]],
      ["mc_summary", [a, 0.5], [0.5, af]],
      ["gum_validation", [k, 1, k - 1, k + 1, 1, k], [k, 1, k - 1, k + 1, 1, k]],
      ["mc_multivariate_summary", [a, 1], [1, af]],
      ["mc_coverage_region_factor", [a, 1, [[k]], [[1]], 0.5], [1, 0.5, [k], [1], af]],
      ["monte_carlo_fixed", [0, d, String(k), 0.5, 8], [0, 0.5, BigInt(k), 8, df]],
      [
        "monte_carlo_fixed_correlated",
        [0, [[k]], [[1]], String(k), 0.5, 8],
        [0, 0.5, BigInt(k), 8, [k], [1]],
      ],
      ["monte_carlo_adaptive", [0, d, String(k), 0.5, k, 20000], [0, 0.5, BigInt(k), 20000, k, df]],
      ["effective_degrees_of_freedom", [c, u, nu], [cf, uf, nf]],
      ["type_b_degrees_of_freedom", [k - 1], [k - 1]],
      ["type_b_rectangular", [k - 1], [k - 1]],
      ["type_b_triangular", [k], [k]],
      ["type_b_arcsine", [k], [k]],
      ["type_b_trapezoidal", [k, k - 1], [k, k - 1]],
      ["type_b_curvilinear_trapezoidal", [k, k - 1], [k, k - 1]],
      ["uncertainty_budget", [0, [[k, 2]], u, nu, [], 0.5], [0, 0.5, [k, 2], uf, nf, []]],
      ["uncertainty_contributions", [c, u], [cf, uf]],
      ["contribution_shares", [c, u], [cf, uf]],
      ["relative_uncertainty_power_model", [c, [[k, 2]], u], [cf, [k, 2], uf]],
    ];
    for (const [name, args, nativeArgs] of cases) {
      const member = Object.keys(g).find(
        (m): boolean => m.toLowerCase() === name.replaceAll("_", ""),
      );
      assert.ok(member);
      const excel = Reflect.get(f, name) as (...args: never[]) => unknown;
      const native = Reflect.get(g, member) as (...args: never[]) => unknown;
      assert.deepEqual(
        packed(excel(...(args as never[]))),
        packed(native(...(nativeArgs as never[]))),
        name,
      );
    }
  });
}
await test("each part 3 module maps invalid input to Excel NUM", (): void => {
  assert.throws((): unknown => f.type_a_correlation([[1]], [[1]]), /#NUM!.*x/);
  assert.throws((): unknown => f.monte_carlo_fixed(0, [], "0", 0.5, 8), /#NUM!.*inputs/);
  assert.throws((): unknown => f.type_b_rectangular(-1), /#NUM!.*half_width/);
  assert.throws((): unknown => f.contribution_shares([[0]], [[0]]), /#NUM!/);
});
await test("new integer arguments reject fractional, nonfinite and out-of-range inputs", (): void => {
  for (const n of [NaN, Infinity, -1, 0.5, 2 ** 32]) {
    assert.throws((): unknown => f.mc_multivariate_summary([[1, 2]], n), /#NUM!.*m/);
    assert.throws((): unknown => f.gum_validation(1, 1, 0, 2, 1, n), /#NUM!.*significant_digits/);
    assert.throws(
      (): unknown => f.monte_carlo_fixed(0, [[0, 0, 1, 0]], "0", 0.5, n),
      /#NUM!.*values/,
    );
  }
});

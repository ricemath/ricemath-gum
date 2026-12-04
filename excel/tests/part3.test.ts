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
    const same = (actual: unknown, expected: unknown): void => {
      assert.deepEqual(packed(actual), packed(expected));
    };
    same(f.type_a_correlation(a, a), g.typeACorrelation(af, af));
    same(f.mc_summary(a, 0.5), g.mcSummary(0.5, af));
    same(f.gum_validation(k, 1, k - 1, k + 1, 1, k), g.gumValidation(k, 1, k - 1, k + 1, 1, k));
    same(f.mc_multivariate_summary(a, 1), g.mcMultivariateSummary(1, af));
    same(
      f.mc_coverage_region_factor(a, 1, [[k]], [[1]], 0.5),
      g.mcCoverageRegionFactor(1, 0.5, [k], [1], af),
    );
    same(f.monte_carlo_fixed(0, d, String(k), 0.5, 8), g.monteCarloFixed(0, 0.5, BigInt(k), 8, df));
    same(
      f.monte_carlo_fixed_correlated(0, [[k]], [[1]], String(k), 0.5, 8),
      g.monteCarloFixedCorrelated(0, 0.5, BigInt(k), 8, [k], [1]),
    );
    same(
      f.monte_carlo_adaptive(0, d, String(k), 0.5, k, 20000),
      g.monteCarloAdaptive(0, 0.5, BigInt(k), 20000, k, df),
    );
    same(f.effective_degrees_of_freedom(c, u, nu), g.effectiveDegreesOfFreedom(cf, uf, nuf));
    same(f.type_b_degrees_of_freedom(k - 1), g.typeBDegreesOfFreedom(k - 1));
    same(f.type_b_rectangular(k - 1), g.typeBRectangular(k - 1));
    same(f.type_b_triangular(k), g.typeBTriangular(k));
    same(f.type_b_arcsine(k), g.typeBArcsine(k));
    same(f.type_b_trapezoidal(k, k - 1), g.typeBTrapezoidal(k, k - 1));
    same(f.type_b_curvilinear_trapezoidal(k, k - 1), g.typeBCurvilinearTrapezoidal(k, k - 1));
    same(
      f.uncertainty_budget(0, [[k, 2]], u, nu, [], 0.5),
      g.uncertaintyBudget(0, 0.5, [k, 2], uf, nuf, []),
    );
    same(f.uncertainty_contributions(c, u), g.uncertaintyContributions(cf, uf));
    same(f.contribution_shares(c, u), g.contributionShares(cf, uf));
    same(
      f.relative_uncertainty_power_model(c, [[k, 2]], u),
      g.relativeUncertaintyPowerModel(cf, [k, 2], uf),
    );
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

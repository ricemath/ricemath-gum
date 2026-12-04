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
    const same = (actual: unknown, expected: unknown): void => {
      assert.deepEqual(packed(actual), packed(expected));
    };
    same(f.type_a_correlation(a, a), gum.f64.typeACorrelation(a.flat(), a.flat()));
    same(f.mc_summary(a, 0.5), gum.f64.mcSummary(0.5, a.flat()));
    same(
      f.gum_validation(k, 1, k - 1, k + 1, 1, k),
      gum.f64.gumValidation(k, 1, k - 1, k + 1, 1, k),
    );
    same(f.mc_multivariate_summary(a, 1), gum.f64.mcMultivariateSummary(1, a.flat()));
    same(
      f.mc_coverage_region_factor(a, 1, [[k]], [[1]], 0.5),
      gum.f64.mcCoverageRegionFactor(1, 0.5, [k], [1], a.flat()),
    );
    same(
      f.monte_carlo_fixed(0, d, String(k), 0.5, 8),
      gum.f64.monteCarloFixed(0, 0.5, BigInt(k), 8, d.flat()),
    );
    same(
      f.monte_carlo_fixed_correlated(0, [[k]], [[1]], String(k), 0.5, 8),
      gum.f64.monteCarloFixedCorrelated(0, 0.5, BigInt(k), 8, [k], [1]),
    );
    same(
      f.monte_carlo_adaptive(0, d, String(k), 0.5, k, 20000),
      gum.f64.monteCarloAdaptive(0, 0.5, BigInt(k), 20000, k, d.flat()),
    );
    same(
      f.effective_degrees_of_freedom(c, u, nu),
      gum.f64.effectiveDegreesOfFreedom(c.flat(), u.flat(), nu.flat()),
    );
    same(f.type_b_degrees_of_freedom(k - 1), gum.f64.typeBDegreesOfFreedom(k - 1));
    same(f.type_b_rectangular(k - 1), gum.f64.typeBRectangular(k - 1));
    same(f.type_b_triangular(k), gum.f64.typeBTriangular(k));
    same(f.type_b_arcsine(k), gum.f64.typeBArcsine(k));
    same(f.type_b_trapezoidal(k, k - 1), gum.f64.typeBTrapezoidal(k, k - 1));
    same(f.type_b_curvilinear_trapezoidal(k, k - 1), gum.f64.typeBCurvilinearTrapezoidal(k, k - 1));
    same(
      f.uncertainty_budget(0, [[k, 2]], u, nu, [], 0.5),
      gum.f64.uncertaintyBudget(0, 0.5, [k, 2], u.flat(), nu.flat(), []),
    );
    same(f.uncertainty_contributions(c, u), gum.f64.uncertaintyContributions(c.flat(), u.flat()));
    same(f.contribution_shares(c, u), gum.f64.contributionShares(c.flat(), u.flat()));
    same(
      f.relative_uncertainty_power_model(c, [[k, 2]], u),
      gum.f64.relativeUncertaintyPowerModel(c.flat(), [k, 2], u.flat()),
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

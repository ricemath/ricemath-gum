import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { GumError, load } from "../../wasm/js/gum.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function bits(value: number): bigint {
  const buffer = new ArrayBuffer(8);
  const view = new DataView(buffer);
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const wasm = process.env.RICEMATH_GUM_WASM;
assert.ok(wasm, "RICEMATH_GUM_WASM must name the wasm module");
const gum = await load(await readFile(wasm));
setEngine(gum);

await test("four functions dispatch row-major ranges with identical f64 bits", (): void => {
  const c = [[1, -2]];
  const u = [[3], [4]];
  const r = [
    [1, 0.25],
    [0.25, 1],
  ];
  const v = [
    [9, 3],
    [3, 16],
  ];
  assert.equal(
    bits(functions.combined_standard_uncertainty(c, u)),
    bits(gum.f64.combinedStandardUncertainty(c.flat(), u.flat())),
  );
  assert.equal(
    bits(functions.combined_standard_uncertainty_correlated(c, u, r)),
    bits(gum.f64.combinedStandardUncertaintyCorrelated(c.flat(), u.flat(), r.flat())),
  );
  assert.equal(
    bits(functions.combined_standard_uncertainty_covariance(c, v)),
    bits(gum.f64.combinedStandardUncertaintyCovariance(c.flat(), v.flat())),
  );
  assert.deepEqual(
    functions
      .output_covariance(
        [
          [1, -2],
          [0, 1],
        ],
        2,
        v,
      )
      .map((row: number[]): bigint[] => row.map(bits)),
    gum.f64.outputCovariance(2, [1, -2, 0, 1], v.flat()).map((x: number): bigint[] => [bits(x)]),
  );
});

await test("invalid inputs name the input and map to NUM", (): void => {
  assert.throws((): unknown => functions.combined_standard_uncertainty([[1]], [[-1]]), /#NUM!.*u/);
  assert.throws((): unknown => functions.combined_standard_uncertainty([], []), /#NUM!.*c/);
  assert.throws(
    (): unknown => functions.combined_standard_uncertainty_correlated([[1]], [[1]], [[2]]),
    /#NUM!.*r/,
  );
  assert.throws(
    (): unknown => functions.combined_standard_uncertainty_covariance([[1]], [[-1]]),
    /#NUM!.*v/,
  );
  for (const m of [NaN, Infinity, 0, -1, 1.5, 2 ** 32]) {
    assert.throws((): unknown => functions.output_covariance([[1]], m, [[1]]), /#NUM!.*m/);
  }
});

await test("GumError mapping and factory preserve other exceptions", (): void => {
  for (const code of ["invalid_input", "no_value", "no_convergence", "bad_call"]) {
    const expected = code === "invalid_input" || code === "no_value" ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new GumError(1, code, "c", "reason");
        }),
      new RegExp(`${expected}.*c`),
    );
  }
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  setErrorFactory((code: string, message: string): Error => new TypeError(`${code}: ${message}`));
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new GumError(1, "invalid_input", "u", "reason");
      }),
    TypeError,
  );
});

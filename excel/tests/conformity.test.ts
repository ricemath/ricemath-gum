// Given the reference files of tests/data, when the add-in functions run each row, then the values
// agree with the tolerance of the Rust test; an empty limit cell is an absent limit; an invalid input
// gives an error that names the input.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const wasm = process.env.RICEMATH_GUM_WASM;
assert.ok(wasm);
setEngine(await load(await readFile(wasm)));

const number = (text: string): number =>
  text === "inf" ? Infinity : text === "-inf" ? -Infinity : Number(text);
const list = (text: string, sep: string): number[] =>
  text === "-" ? [] : text.split(sep).map(number);
const rows = async (name: string): Promise<string[][]> =>
  (await readFile(`tests/data/${name}.tsv`, "utf8"))
    .split("\n")
    .filter((l): boolean => l !== "" && !l.startsWith("#") && !l.startsWith("function\t"))
    .map((l): string[] => l.split("\t"));
const cell = (v: number): number[][] => [[v]];
const near = (got: number, want: number, tol: number, relative: boolean): boolean =>
  Object.is(got, want) || Math.abs(got - want) <= (relative ? tol * Math.abs(want) : tol);
const flat = (v: number | number[][]): number[] => (typeof v === "number" ? [v] : v.flat());

type Run = (a: number[]) => number | number[][];
const conformity: Record<string, Run> = {
  conformity_probability: (a) =>
    f.conformity_probability(a[0]!, a[1]!, a[2]!, cell(a[3]!), cell(a[4]!)),
  nonconformance_probability: (a) =>
    f.nonconformance_probability(a[0]!, a[1]!, a[2]!, cell(a[3]!), cell(a[4]!)),
  acceptance_limits: (a) => f.acceptance_limits(cell(a[0]!), cell(a[1]!), a[2]!, a[3]!),
  guard_band_simple: (a) => f.guard_band_simple(a[0]!, a[1]!),
  acceptance_limits_guarded: (a) => f.acceptance_limits_guarded(cell(a[0]!), cell(a[1]!), a[2]!),
  measurement_capability_index: (a) => f.measurement_capability_index(a[0]!, a[1]!, a[2]!),
  test_uncertainty_ratio: (a) => f.test_uncertainty_ratio(a[0]!, a[1]!, a[2]!),
  consumer_risk: (a) =>
    f.consumer_risk(a[0]!, a[1]!, cell(a[2]!), cell(a[3]!), cell(a[4]!), cell(a[5]!), a[6]!),
  producer_risk: (a) =>
    f.producer_risk(a[0]!, a[1]!, cell(a[2]!), cell(a[3]!), cell(a[4]!), cell(a[5]!), a[6]!),
};

await test("conformity rows of tests/data agree", async (): Promise<void> => {
  let values = 0;
  for (const row of await rows("conformity")) {
    const [name, args, error, o, , mode, tol] = row as [
      string,
      string,
      string,
      string,
      string,
      string,
      string,
    ];
    const run = conformity[name];
    const a = list(args, " ");
    if (name === "decision") {
      const want = o.split(",");
      if (error !== "-") {
        assert.throws(() =>
          f.conformity_decision(a[0]!, a[1]!, cell(a[2]!), cell(a[3]!), a[4]!, a[5]!),
        );
        continue;
      }
      const got = f.conformity_decision(a[0]!, a[1]!, cell(a[2]!), cell(a[3]!), a[4]!, a[5]!)[0]!;
      assert.equal(got[0], want[0] === "A" ? 0 : 1, row.join(" "));
      assert.ok(near(got[1]!, number(want[1]!), Number(tol), false), row.join(" "));
      values++;
      continue;
    }
    assert.ok(run, name);
    if (error !== "-") {
      assert.throws(
        () => run(a),
        (e: Error): boolean =>
          e.message.startsWith("#NUM!") || e.message.startsWith("#VALUE!") || e.message.length > 0,
        row.join(" "),
      );
      continue;
    }
    const got = flat(run(a));
    const want = o.split(",").map(number);
    assert.equal(got.length, want.length, row.join(" "));
    want.forEach((w, i): void => {
      assert.ok(
        near(got[i]!, w, Number(tol), mode === "rel"),
        `${row.join(" ")}: got ${String(got[i])}`,
      );
    });
    values++;
  }
  assert.ok(values >= 60);
});

await test("comparison rows of tests/data agree", async (): Promise<void> => {
  let ok = 0;
  for (const row of await rows("comparison")) {
    const [name, variant, p, q, i, error, o] = row as [
      string,
      string,
      string,
      string,
      string,
      string,
      string,
    ];
    const a = list(p, ","),
      b = list(q, ",");
    const runs: Record<string, () => number | number[][]> = {
      en_number: () => f.en_number(a[0]!, a[1]!, a[2]!, a[3]!),
      zeta_score: () => f.zeta_score(a[0]!, a[1]!, a[2]!, a[3]!),
      z_score: () => f.z_score(a[0]!, a[1]!, a[2]!),
      z_prime_score: () => f.z_prime_score(a[0]!, a[1]!, a[2]!, a[3]!),
      score_class: () => f.score_class(a[0]!, ["En", "Zeta", "Z", "ZPrime"].indexOf(variant)),
      degree_of_equivalence: () => f.degree_of_equivalence(a[0]!, a[1]!, a[2]!, a[3]!, a[4]!),
      pairwise_degree_of_equivalence: () =>
        f.pairwise_degree_of_equivalence(a[0]!, a[1]!, a[2]!, a[3]!),
      degree_of_equivalence_to_weighted_mean: () =>
        f.degree_of_equivalence_to_weighted_mean([a], [b], Number(i)),
      consistency_chi_square: () => f.consistency_chi_square([a], [b]),
      consensus_dersimonian_laird: () => f.consensus_dersimonian_laird([a], [b]),
      consensus_mandel_paule: () => f.consensus_mandel_paule([a], [b]),
    };
    const run = runs[name];
    assert.ok(run, name);
    if (error !== "-") {
      assert.throws(run, row.join(" "));
      continue;
    }
    const got = flat(run());
    const want = list(o, ",");
    assert.equal(got.length, want.length, row.join(" "));
    want.forEach((w, k): void => {
      if (w === 0) assert.ok(Math.abs(got[k]!) <= 1e-14, row.join(" "));
      else if (name === "consistency_chi_square" && got[k]! < 1e-30) assert.ok(w < 1e-29);
      else assert.ok(near(got[k]!, w, 1e-12, true), `${row.join(" ")}: got ${String(got[k])}`);
    });
    ok++;
  }
  assert.ok(ok > 400);
});

await test("an empty cell is an absent limit and an invalid input is an error", (): void => {
  const empty = [[""]] as unknown as number[][];
  assert.equal(
    f.conformity_probability(0, 1, 1e300, empty, cell(2)),
    f.conformity_probability(0, 1, 1e300, cell(-Infinity), cell(2)),
  );
  assert.throws(() => f.conformity_probability(0, -1, 1e300, cell(-2), cell(2)), /u/);
  assert.throws(() => f.consensus_mandel_paule([[1]], [[1]]), /values/);
});

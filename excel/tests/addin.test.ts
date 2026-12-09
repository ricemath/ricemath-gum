import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "gum-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): string {
  const result = spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}
function rejects(dir: string, args: string[], pattern: RegExp): void {
  const result = spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, pattern);
}
await test("metadata is current and the registration map covers exactly 43 ids", (): void => {
  const dir = sandbox();
  run(dir, "functions-json", "--check");
  const metadata = JSON.parse(
    readFileSync(join(dir, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; result: { type: string; dimensionality: string } }[];
  };
  const register = readFileSync(join(dir, "excel/src/register.ts"), "utf8");
  const ids = [...register.matchAll(/^  ([A-Z_]+): f\./gm)].map((match): string =>
    String(match[1]),
  );
  assert.equal(metadata.functions.length, 43);
  const result = (id: string): unknown =>
    metadata.functions.find((fn): boolean => fn.id === id)?.result;
  assert.deepEqual(result("MC_SUMMARY"), { type: "number", dimensionality: "matrix" });
  assert.deepEqual(result("GUM_VALIDATION"), { type: "any", dimensionality: "matrix" });
  assert.deepEqual(result("NORMAL_CDF"), { type: "number", dimensionality: "scalar" });
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});
await test("changed parameter text reports the function and the first differing line", (): void => {
  const dir = sandbox(),
    path = join(dir, "excel/src/functions.ts");
  writeFileSync(path, readFileSync(path, "utf8").replace("@param c Nonempty", "@param c Changed"));
  rejects(dir, ["functions-json", "--check"], /COMBINED_STANDARD_UNCERTAINTY.*line/);
});
await test("missing description and parameter text name the function", (): void => {
  for (const text of [
    "Combined standard uncertainty of independent inputs.",
    "Nonempty finite sensitivities, output unit per input unit, row by row.",
  ]) {
    const dir = sandbox(),
      path = join(dir, "excel/src/functions.ts");
    writeFileSync(path, readFileSync(path, "utf8").replace(text, ""));
    rejects(dir, ["functions-json"], /COMBINED_STANDARD_UNCERTAINTY/);
  }
});
await test("manifest accepts the add-in and rejects namespace, missing resource and malformed XML", (): void => {
  const dir = sandbox(),
    path = join(dir, "excel/manifest.xml");
  run(dir, "check-manifest");
  const original = readFileSync(path, "utf8");
  for (const [from, to, error] of [
    ['DefaultValue="GUM"', 'DefaultValue="OTHER"', /namespace/i],
    ["functions.json", "missing.json", /missing.json/],
    ["</OfficeApp>", "</Broken>", /XML/i],
    ["0.1.1.0", "0.2.0.0", /version/i],
  ] as const) {
    writeFileSync(path, original.replace(from, to));
    rejects(dir, ["check-manifest"], error);
  }
});
await test("build preserves wrapper imports and writes every manifest resource", (): void => {
  const dir = sandbox(),
    out = join(dir, "dist");
  cpSync(new URL("wasm/js", root), join(dir, "wasm/js"), { recursive: true });
  const output = run(dir, "build", out);
  assert.match(output, /SKIPPED: wasm module is not built/);
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/gum.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(out, file)).length, file);
  }
  const compiled = readFileSync(join(out, "excel/src/register.js"), "utf8");
  assert.match(compiled, /"..\/..\/wasm\/js\/gum.js"/);
  assert.match(compiled, /".\/functions.js"/);
});

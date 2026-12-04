import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function block(document: string, language: string, after = ""): string {
  const offset = after ? document.indexOf(after) : 0;
  assert.ok(offset >= 0, `Missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(document.slice(offset));
  assert.ok(match?.[1], `Missing ${language} block`);
  return match[1];
}
function compareOutput(document: string, actual: string): void {
  const expected = block(document, "text", marker).split("\n");
  const lines = actual.split("\n");
  for (let i = 0; i < Math.max(expected.length, lines.length); i++) {
    assert.equal(lines[i], expected[i], `Example output differs at line ${String(i + 1)}`);
  }
}
await test("documented Excel example matches the wasm output and source", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_GUM_WASM;
  assert.ok(wasm, "RICEMATH_GUM_WASM must name the wasm module");
  const example = new URL("../examples/example.ts", import.meta.url);
  const result = spawnSync(process.execPath, ["--experimental-strip-types", fileURLToPath(example), wasm], {
    encoding: "utf8",
    timeout: 10000,
  });
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  assert.equal(block(document, "ts", marker), await readFile(example, "utf8"));
});
await test("changed example output fails with the differing line", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const output = block(document, "text", marker);
  const changed = document.replace(output, output.replace(/^[^\n]+/, "changed output"));
  assert.throws((): void => compareOutput(changed, output), /differs at line 1/);
});
await test("document covers every Excel id, required section and owner checks", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`\`GUM.${id}\``), `Missing Excel id: ${id}`);
  }
  for (const section of ["Status", "Functions", "Errors", "How it works", "Build and sideload", "Lint and tests", "Example"]) {
    assert.ok(document.includes(`## ${section}\n`), `Missing section: ${section}`);
  }
  assert.match(document, /Owner steps/);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /TODO/);
});
